use crate::{
    config::{Config, Filters, list},
    notify::telegram_message,
    state::{Chat, Shared},
};
use reqwest::Client;
use serde::Deserialize;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{Notify, watch};

#[derive(Deserialize)]
struct Updates {
    ok: bool,
    result: Vec<Update>,
}
#[derive(Deserialize)]
struct Update {
    update_id: i64,
    message: Option<Message>,
}
#[derive(Deserialize)]
struct Message {
    chat: ChatId,
    from: Option<User>,
    text: Option<String>,
}
#[derive(Deserialize)]
struct ChatId {
    id: i64,
}
#[derive(Deserialize)]
struct User {
    id: i64,
}

fn authorized(config: &Config, chat: i64, user: Option<i64>) -> bool {
    config.allowed_chats.contains(&chat)
        || (chat > 0 && user == Some(chat) && config.allowed_users.contains(&chat))
}

fn selected_text(filters: &Filters, language: &str) -> String {
    let label = |v: &[String]| {
        if v.is_empty() {
            "all".into()
        } else {
            v.join(", ")
        }
    };
    let heading = if language == "fr" {
        ["Modèles", "Systèmes", "Datacenters", "Régions", "Filiales"]
    } else {
        [
            "Models",
            "Systems",
            "Datacenters",
            "Regions",
            "Subsidiaries",
        ]
    };
    format!(
        "{}: {}\n{}: {}\n{}: {}\n{}: {}\n{}: {}",
        heading[0],
        label(&filters.models),
        heading[1],
        label(&filters.systems),
        heading[2],
        label(&filters.centers),
        heading[3],
        label(&filters.regions),
        heading[4],
        label(&filters.subsidiaries)
    )
}

fn update_filters(filters: &mut Filters, command: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        return Err("Supply a comma-separated list or all.".into());
    }
    let mut candidate = filters.clone();
    let selected = list(value);
    match command {
        "/models" => candidate.models = selected,
        "/systems" => candidate.systems = selected,
        "/datacenters" => candidate.centers = selected,
        "/regions" => candidate.regions = selected,
        "/subsidiaries" => candidate.subsidiaries = selected,
        _ => return Err("Unknown filter".into()),
    }
    candidate.validate()?;
    *filters = candidate;
    Ok(())
}

async fn handle(
    config: &Config,
    state: &Shared,
    message: &Message,
    trigger: &Notify,
    refreshed: &mut watch::Receiver<u64>,
) -> Option<String> {
    let chat = message.chat.id;
    let text = message.text.as_deref()?.trim();
    if !authorized(config, chat, message.from.as_ref().map(|u| u.id)) {
        return None;
    }
    let (cmd, args) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let cmd = cmd.split('@').next().unwrap_or("");
    let mut store = state.lock().await;
    let mut next = store.data.clone();
    let settings = next.chats.entry(chat).or_insert_with(|| Chat {
        filters: config.filters.clone(),
        watching: false,
    });
    let reply = match cmd {
        "/start" | "/help" if config.telegram_language == "fr" => "VPS Checker OVHcloud\n/settings — afficher les filtres\n/models <codes|all> — modèles\n/systems <linux,windows|all> — systèmes\n/datacenters <codes|all> — datacenters\n/regions <préfixes|all> — régions\n/subsidiaries <codes|all> — filiales\n/check — consulter le stock\n/watch — activer la surveillance\n/stop — arrêter la surveillance\n/id — identifiant du chat".into(),
        "/start" | "/help" => "OVHcloud VPS Checker\n/settings — current filters\n/models <codes|all>\n/systems <linux,windows|all>\n/datacenters <codes|all>\n/regions <prefixes|all>\n/subsidiaries <codes|all>\n/check — latest stock, refresh requested\n/watch — enable alerts\n/stop — disable alerts\n/id — chat ID".into(),
        "/settings" => format!("{}\n{}: {}", selected_text(&settings.filters, &config.telegram_language), if config.telegram_language == "fr" { "Surveillance" } else { "Monitoring" }, if settings.watching { if config.telegram_language == "fr" { "activée" } else { "enabled" } } else if config.telegram_language == "fr" { "arrêtée" } else { "disabled" }),
        "/id" => chat.to_string(),
        "/watch" => { settings.watching = true; trigger.notify_one(); if config.telegram_language == "fr" { "Surveillance activée." } else { "Monitoring enabled." }.into() },
        "/stop" => { settings.watching = false; next.queue.retain(|e| e.target != crate::state::Target::Telegram(chat)); if config.telegram_language == "fr" { "Surveillance arrêtée." } else { "Monitoring disabled." }.into() },
        "/models" | "/systems" | "/datacenters" | "/regions" | "/subsidiaries" => match update_filters(&mut settings.filters, cmd, args) {
            Ok(()) => { trigger.notify_one(); selected_text(&settings.filters, &config.telegram_language) },
            Err(e) => if config.telegram_language == "fr" { match e.as_str() { "Supply a comma-separated list or all." => "Indiquez une liste séparée par des virgules ou all.", "Systems must be linux or windows" => "Les systèmes doivent être linux ou windows.", "Unknown OVH subsidiary" => "Filiale OVHcloud inconnue.", _ => "Filtre invalide." }.into() } else { e },
        },
        "/check" => {
            let filters = settings.filters.clone();
            if let Err(error) = store.commit(next) { eprintln!("State storage error: {error}"); return Some(if config.telegram_language == "fr" { "Erreur de sauvegarde des données." } else { "State storage error." }.into()); }
            drop(store);
            refreshed.borrow_and_update();
            trigger.notify_one();
            let completed = tokio::time::timeout(Duration::from_secs(90), refreshed.changed()).await.is_ok_and(|result| result.is_ok());
            let store = state.lock().await;
            let rows: Vec<_> = store.data.observations.iter().filter(|o| o.selected(&filters) && o.status == crate::model::Availability::Available).map(|o| format!("{} — {} · {} · {} · {}", o.name, o.location(&config.telegram_language), if o.is_kimsufi() { o.key.variant.clone() } else { o.key.system.to_uppercase() }, o.key.subsidiary, if o.key.remote_storage { if config.telegram_language == "fr" { "stockage distant" } else { "remote storage" } } else if config.telegram_language == "fr" { "stockage local" } else { "local storage" })).collect();
            let title = match (config.telegram_language.as_str(), completed) { ("fr", true) => "Dernières observations reçues (certaines filiales peuvent être obsolètes)", ("fr", false) => "Actualisation en cours — observations mémorisées", (_, true) => "Latest successful observations (unreachable subsidiaries may be stale)", _ => "Refresh still pending — cached observations" };
            return Some(if rows.is_empty() { format!("{title}: {}", if config.telegram_language == "fr" { "aucun stock disponible signalé." } else { "no available stock reported." }) } else { format!("{title}:\n{}",rows.join("\n")) });
        }
        _ => return None,
    };
    if let Err(error) = store.commit(next) {
        eprintln!("Failed to store Telegram settings: {error}");
        return Some(
            if config.telegram_language == "fr" {
                "Erreur de sauvegarde des données."
            } else {
                "State storage error."
            }
            .into(),
        );
    }
    Some(reply)
}

pub async fn worker(
    client: Client,
    config: Config,
    state: Shared,
    trigger: Arc<Notify>,
    mut refreshed: watch::Receiver<u64>,
) {
    let Some(token) = config.telegram.clone() else {
        return;
    };
    if config.dry_run {
        return;
    }
    let url = format!("https://api.telegram.org/bot{token}/getUpdates");
    let mut delay = 2u64;
    loop {
        let offset = state.lock().await.data.update_offset;
        let response = client
            .get(&url)
            .query(&[
                ("offset", offset.to_string()),
                ("timeout", "20".into()),
                ("allowed_updates", "[\"message\"]".into()),
            ])
            .send()
            .await;
        let response = match response {
            Ok(r) => r,
            Err(_) => {
                eprintln!("Telegram polling network failure");
                tokio::time::sleep(Duration::from_secs(delay)).await;
                delay = (delay * 2).min(300);
                continue;
            }
        };
        if !response.status().is_success() {
            let wait = response
                .headers()
                .get("retry-after")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(delay)
                .clamp(1, 3600);
            eprintln!("Telegram polling returned HTTP {}", response.status());
            tokio::time::sleep(Duration::from_secs(wait)).await;
            delay = (delay * 2).min(300);
            continue;
        }
        let Ok(updates) = response.json::<Updates>().await else {
            tokio::time::sleep(Duration::from_secs(10)).await;
            continue;
        };
        if !updates.ok {
            tokio::time::sleep(Duration::from_secs(delay)).await;
            continue;
        }
        delay = 2;
        for update in updates.result {
            if let Some(message) = update.message
                && let Some(reply) =
                    handle(&config, &state, &message, &trigger, &mut refreshed).await
            {
                for part in split_message(&reply) {
                    if telegram_message(&client, &token, message.chat.id, &part, false)
                        .await
                        .is_err()
                    {
                        eprintln!("Telegram command response failed");
                        break;
                    }
                }
            }
            let mut store = state.lock().await;
            let mut next = store.data.clone();
            next.update_offset = next.update_offset.max(update.update_id.saturating_add(1));
            if let Err(error) = store.commit(next) {
                eprintln!("Failed to store Telegram offset: {error}");
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

fn split_message(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if current.len() + ch.len_utf8() > 3500 {
            parts.push(std::mem::take(&mut current));
        }
        current.push(ch);
    }
    if !current.is_empty() {
        parts.push(current);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_validation_and_message_limits() {
        let mut filters = Filters::default();
        assert!(update_filters(&mut filters, "/systems", "linux,windows").is_ok());
        assert!(update_filters(&mut filters, "/systems", "invalid").is_err());
        assert_eq!(filters.systems, vec!["linux", "windows"]);
        assert!(update_filters(&mut filters, "/systems", "all").is_ok());
        assert!(filters.systems.is_empty());
        let text = "🖥️".repeat(3000);
        let pieces = split_message(&text);
        assert!(pieces.iter().all(|p| p.len() <= 3500));
        assert_eq!(pieces.join(""), text);
    }
}
