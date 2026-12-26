use crate::{
    config::Config,
    state::{Event, Shared, Target},
};
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

pub struct DeliveryError {
    pub retry: Duration,
    pub permanent: bool,
}

#[derive(Deserialize)]
struct RateLimit {
    retry_after: Option<f64>,
    parameters: Option<Parameters>,
}
#[derive(Deserialize)]
struct Parameters {
    retry_after: Option<u64>,
}

pub async fn deliver(
    client: &Client,
    url: &str,
    body: Value,
    dry_run: bool,
) -> Result<(), DeliveryError> {
    if dry_run {
        return Ok(());
    }
    let response = client
        .post(url)
        .json(&body)
        .send()
        .await
        .map_err(|_| DeliveryError {
            retry: Duration::from_secs(30),
            permanent: false,
        })?;
    if response.status().is_success() {
        return Ok(());
    }
    let status = response.status();
    let header = response
        .headers()
        .get("retry-after")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.parse::<f64>().ok());
    let body = response.json::<RateLimit>().await.ok();
    let body_retry = body.and_then(|b| {
        b.retry_after
            .or_else(|| b.parameters.and_then(|p| p.retry_after.map(|x| x as f64)))
    });
    let wait = header
        .or(body_retry)
        .unwrap_or(30.0)
        .ceil()
        .clamp(1.0, 3600.0) as u64;
    Err(DeliveryError {
        retry: Duration::from_secs(wait),
        permanent: status.is_client_error()
            && status != StatusCode::TOO_MANY_REQUESTS
            && status != StatusCode::REQUEST_TIMEOUT,
    })
}

pub fn message(event: &Event) -> String {
    format!(
        "OVHcloud VPS stock\n{}\n{} UTC\n{}",
        event.observation.description(),
        event.detected.format("%Y-%m-%d %H:%M:%S"),
        event.observation.offer_url()
    )
}

pub async fn send_event(
    client: &Client,
    config: &Config,
    event: &Event,
) -> Result<(), DeliveryError> {
    match event.target {
        Target::Discord => {
            let Some(url) = &config.discord else {
                return Ok(());
            };
            let color = if event.observation.status == crate::model::Availability::Available {
                0x2ecc71
            } else {
                0xe74c3c
            };
            deliver(client, url, json!({"embeds":[{"title":"OVHcloud VPS stock","description":event.observation.description(),"timestamp":event.detected.to_rfc3339(),"url":event.observation.offer_url(),"color":color}],"allowed_mentions":{"parse":[]}}), config.dry_run).await
        }
        Target::Telegram(chat) => {
            let Some(token) = &config.telegram else {
                return Ok(());
            };
            telegram_message(client, token, chat, &message(event), config.dry_run).await
        }
    }
}

pub async fn telegram_message(
    client: &Client,
    token: &str,
    chat: i64,
    text: &str,
    dry_run: bool,
) -> Result<(), DeliveryError> {
    let url = format!("https://api.telegram.org/bot{token}/sendMessage");
    deliver(
        client,
        &url,
        json!({"chat_id":chat,"text":text,"link_preview_options":{"is_disabled":true}}),
        dry_run,
    )
    .await
}

pub async fn worker(client: Client, config: Config, state: Shared, telegram: bool) {
    let mut delay = Duration::from_secs(1);
    loop {
        let event = {
            let store = state.lock().await;
            store
                .data
                .queue
                .iter()
                .find(|e| matches!(e.target, Target::Telegram(_)) == telegram)
                .cloned()
        };
        let Some(event) = event else {
            tokio::time::sleep(Duration::from_secs(1)).await;
            continue;
        };
        if let Err(error) = send_event(&client, &config, &event).await {
            eprintln!(
                "{} notification delivery failed (event {})",
                if telegram { "Telegram" } else { "Discord" },
                event.id
            );
            // Keep pending deliveries even for an invalid or revoked credential; allow operator correction.
            delay = if error.permanent {
                Duration::from_secs(300)
            } else {
                (delay * 2).max(error.retry).min(Duration::from_secs(3600))
            };
            tokio::time::sleep(delay).await;
            continue;
        }
        let mut store = state.lock().await;
        let mut next = store.data.clone();
        next.queue.retain(|e| e.id != event.id);
        if let Err(error) = store.commit(next) {
            eprintln!("Could not record notification delivery: {error}");
            drop(store);
            tokio::time::sleep(Duration::from_secs(30)).await;
        } else {
            delay = Duration::from_secs(1);
        }
    }
}
