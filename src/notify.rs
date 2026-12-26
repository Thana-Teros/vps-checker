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
        description(event),
        timestamp(event),
        event.observation.offer_url()
    )
}

fn timestamp(event: &Event) -> String {
    event
        .detected
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| event.detected.unix_timestamp().to_string())
}

fn description(event: &Event) -> String {
    let mut description = event.observation.description();
    if event.subsidiaries.len() > 1 {
        description.push_str(&format!(
            "\nMatching subsidiary changes: {}",
            event.subsidiaries.join(", ")
        ));
    }
    description
}

fn discord_payload(event: &Event) -> Value {
    let color = if event.observation.status == crate::model::Availability::Available {
        0x2ecc71
    } else {
        0xe74c3c
    };
    json!({"embeds":[{"title":"OVHcloud VPS stock","description":description(event),"timestamp":timestamp(event),"url":event.observation.offer_url(),"color":color}],"allowed_mentions":{"parse":[]}})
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
            deliver(client, url, discord_payload(event), config.dry_run).await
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };

    #[tokio::test]
    async fn handles_http_429_and_connection_error() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let mock = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut buffer = [0; 8192];
            let size = socket.read(&mut buffer).unwrap();
            assert!(String::from_utf8_lossy(&buffer[..size]).contains("POST / HTTP/1.1"));
            let body = r#"{"parameters":{"retry_after":17}}"#;
            write!(socket,"HTTP/1.1 429 Too Many Requests\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body).unwrap();
        });
        let client = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(3))
            .build()
            .unwrap();
        let error = deliver(&client, &url, json!({"test":true}), false)
            .await
            .err()
            .unwrap();
        assert_eq!(error.retry, Duration::from_secs(17));
        assert!(!error.permanent);
        mock.join().unwrap();
        assert!(deliver(&client, &url, json!({}), false).await.is_err());
        assert!(deliver(&client, &url, json!({}), true).await.is_ok());
    }
}
