mod config;
mod kimsufi;
mod model;
mod notify;
mod ovh;
mod state;
mod telegram;

use config::{Config, SUBSIDIARIES};
use state::{Shared, Store};
use std::{
    collections::BTreeMap,
    path::Path,
    sync::Arc,
    time::{Duration, Instant, SystemTime},
};
use tokio::{
    sync::{Mutex, Notify, watch},
    task::JoinSet,
};

struct Source {
    plans: ovh::Plans,
    last_catalog: Option<Instant>,
    last_attempt: Option<Instant>,
    next_attempt: Instant,
    failures: u32,
}

async fn monitor(
    client: reqwest::Client,
    config: Config,
    state: Shared,
    trigger: Arc<Notify>,
    refreshed: watch::Sender<u64>,
) {
    let mut sources: BTreeMap<_, _> = SUBSIDIARIES
        .iter()
        .flat_map(|s| {
            [
                (*s, "vps"),
                (*s, "kimsufi"),
                (*s, "eco"),
                (*s, "baremetalServers"),
            ]
        })
        .filter(|(_, kind)| match *kind {
            "vps" => config.vps,
            "kimsufi" => config.kimsufi,
            _ => !config.dedicated.is_empty(),
        })
        .map(|s| {
            (
                s,
                Source {
                    plans: BTreeMap::new(),
                    last_catalog: None,
                    last_attempt: None,
                    next_attempt: Instant::now(),
                    failures: 0,
                },
            )
        })
        .collect();
    let mut force = false;
    loop {
        let filters = {
            let store = state.lock().await;
            let mut filters: Vec<_> = store
                .data
                .chats
                .values()
                .filter(|chat| chat.watching || force)
                .map(|chat| chat.filters.clone())
                .collect();
            if (config.discord.is_some() && config.autostart) || config.dry_run {
                filters.push(config.filters.clone());
            }
            filters
        };
        let mut successes = 0;
        let mut observations = 0;
        let mut batch = Vec::new();
        let started = Instant::now();
        for (&(subsidiary, kind), source) in &mut sources {
            let active: Vec<_> = filters
                .iter()
                .filter(|filter| config::matches(&filter.subsidiaries, subsidiary))
                .collect();
            if active.is_empty() {
                continue;
            }
            if source.next_attempt > Instant::now() {
                continue;
            }
            source.last_attempt = Some(Instant::now());
            // Fetch all subsidiaries so Telegram can change its filters without another monitor.
            let refresh = source
                .last_catalog
                .is_none_or(|last| last.elapsed() >= config.refresh);
            if refresh {
                match match kind {
                    "kimsufi" => kimsufi::catalog(&client, subsidiary).await,
                    "vps" => ovh::catalog(&client, subsidiary).await,
                    _ => kimsufi::dedicated_catalog(&client, subsidiary, kind, &config).await,
                } {
                    Ok(plans) => {
                        source.plans = plans;
                        source.last_catalog = Some(Instant::now());
                    }
                    Err(error) => eprintln!("{subsidiary}: {error}"),
                }
            }
            let selected: ovh::Plans = source
                .plans
                .iter()
                .filter(|(plan, _)| active.iter().any(|filter| filter.selects_plan(plan)))
                .map(|(plan, name)| (plan.clone(), name.clone()))
                .collect();
            let result = if source.plans.is_empty() {
                Err("no usable catalog".into())
            } else if selected.is_empty() {
                Err("no selected plan in catalog".into())
            } else if kind != "vps" {
                kimsufi::stock(&client, subsidiary, &selected).await
            } else {
                ovh::stock(&client, subsidiary, &selected).await
            };
            match result {
                Ok(rows) => {
                    println!(
                        "{} {subsidiary}: {} observations",
                        match kind {
                            "vps" => "VPS",
                            "kimsufi" => "Kimsufi",
                            "eco" => "Eco",
                            _ => "Bare Metal",
                        },
                        rows.len()
                    );
                    observations += rows.len();
                    batch.extend(rows);
                    successes += 1;
                    source.failures = 0;
                }
                Err(error) => {
                    eprintln!("{subsidiary}: {error}");
                    source.failures = source.failures.saturating_add(1);
                }
            }
            let backoff = config
                .interval
                .saturating_mul(2u32.pow(source.failures.min(6)))
                .min(Duration::from_secs(3600));
            source.next_attempt = Instant::now() + backoff;
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
        if !batch.is_empty() {
            let mut store = state.lock().await;
            let mut next = store.data.clone();
            next.apply(batch, &config);
            if let Err(error) = store.commit(next) {
                eprintln!("Persisting stock failed: {error}");
                successes = 0;
            }
        }
        println!(
            "OVH poll: {successes} subsidiary responses, {observations} observations; elapsed {}s",
            started.elapsed().as_secs()
        );
        if successes > 0
            || filters.is_empty()
            || (!config.vps && !config.kimsufi && config.dedicated.is_empty())
        {
            let health = state::sidecar(&config.bot_path, ".health");
            if let Err(error) = std::fs::write(
                health,
                time::OffsetDateTime::now_utc().unix_timestamp().to_string(),
            ) {
                eprintln!("Health write failed: {error}");
            }
        }
        if force {
            refreshed.send_modify(|generation| *generation = generation.saturating_add(1));
        }
        force = false;
        tokio::select! {
            _ = tokio::time::sleep(config.interval) => {},
            _ = trigger.notified() => {
                force = true;
                let now = Instant::now();
                for source in sources.values_mut().filter(|source| source.failures == 0) {
                    let next = source.last_attempt.map_or(now, |last| last + Duration::from_secs(30));
                    source.next_attempt = source.next_attempt.min(next);
                }
                let next = sources.values().filter(|source| source.failures == 0).map(|source| source.next_attempt).max().unwrap_or(now);
                tokio::time::sleep_until(tokio::time::Instant::from_std(next)).await;
            },
        }
    }
}

async fn shutdown() {
    #[cfg(unix)]
    {
        if let Ok(mut term) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = term.recv() => {} }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

fn health(path: &Path, interval: Duration) -> bool {
    std::fs::metadata(state::sidecar(path, ".health"))
        .and_then(|m| m.modified())
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age < interval.saturating_mul(4) + Duration::from_secs(180))
}

async fn run() -> Result<(), String> {
    if std::env::args().any(|arg| arg == "--version") {
        println!("vps-checker {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let config = Config::load()?;
    if std::env::args().any(|arg| arg == "--health") {
        if health(&config.bot_path, config.interval) {
            return Ok(());
        }
        return Err("Health check: no recent successful OVH poll".into());
    }
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .connect_timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("vps-checker/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| "HTTP client creation failed")?;
    let mut store = Store::open_catalogs(&config.path, &config.kimsufi_path, &config.bot_path)?
        .with_dedicated(&config.dedicated_path)?;
    match std::fs::remove_file(state::sidecar(&config.bot_path, ".health")) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("Cannot reset health file: {error}")),
    }
    let mut next = store.data.clone();
    next.initialize(&config);
    store.commit(next)?;
    let state = Arc::new(Mutex::new(store));
    let trigger = Arc::new(Notify::new());
    let (refreshed, refresh_receiver) = watch::channel(0u64);
    let mut workers = JoinSet::new();
    workers.spawn(monitor(
        client.clone(),
        config.clone(),
        state.clone(),
        trigger.clone(),
        refreshed,
    ));
    if config.discord.is_some() {
        workers.spawn(notify::worker(
            client.clone(),
            config.clone(),
            state.clone(),
            false,
        ));
    }
    if config.telegram.is_some() {
        workers.spawn(notify::worker(
            client.clone(),
            config.clone(),
            state.clone(),
            true,
        ));
        if !config.dry_run {
            workers.spawn(telegram::worker(
                client,
                config,
                state,
                trigger,
                refresh_receiver,
            ));
        }
    }
    tokio::select! {
        _ = shutdown() => println!("Shutting down"),
        result = workers.join_next() => { eprintln!("A service task ended unexpectedly: {}", result.is_some()); workers.shutdown().await; return Err("worker stopped".into()); },
    }
    workers.shutdown().await;
    Ok(())
}

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
