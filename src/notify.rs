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

fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn event_text(event: &Event, language: &str) -> (String, String, String) {
    let obs = &event.observation;
    let available = obs.status == crate::model::Availability::Available;
    let (title, status, at, location) = match (language, available) {
        ("fr", true) => (
            "VPS OVHcloud — disponible",
            "disponible",
            "à",
            "Localisation",
        ),
        ("fr", false) => (
            "VPS OVHcloud — indisponible",
            "indisponible",
            "à",
            "Localisation",
        ),
        (_, true) => ("OVHcloud VPS — available", "available", "at", "Location"),
        (_, false) => (
            "OVHcloud VPS — unavailable",
            "unavailable",
            "at",
            "Location",
        ),
    };
    let system = if obs.is_dedicated() {
        format!(" · {}", obs.key.variant)
    } else if event.show_system.unwrap_or(true) {
        format!(" · {}", obs.key.system.to_uppercase())
    } else {
        String::new()
    };
    let storage = if !obs.is_dedicated() && event.show_storage.unwrap_or(true) {
        match (language, obs.key.remote_storage) {
            ("fr", true) => " · stockage distant",
            ("fr", false) => " · stockage local",
            (_, true) => " · remote storage",
            _ => " · local storage",
        }
    } else {
        ""
    };
    let market = if event.show_subsidiaries.unwrap_or(true) {
        let subsidiaries = if event.subsidiaries.is_empty() {
            obs.key.subsidiary.clone()
        } else {
            event.subsidiaries.join(", ")
        };
        format!(" · {}", subsidiaries)
    } else {
        String::new()
    };
    let time = event.detected.time();
    let line = format!(
        "{} {} {} {:02}:{:02}:{:02} UTC{}{}{}",
        obs.name,
        status,
        at,
        time.hour(),
        time.minute(),
        time.second(),
        system,
        storage,
        market
    );
    (
        if obs.is_dedicated() {
            title
                .replace("VPS OVHcloud", &format!("{} OVHcloud", obs.family()))
                .replace("OVHcloud VPS", &format!("OVHcloud {}", obs.family()))
        } else {
            title.into()
        },
        line,
        format!("{} : {}", location, obs.location(language)),
    )
}

fn discord_payload(event: &Event, language: &str) -> Value {
    let (title, line, location) = event_text(event, language);
    let obs = &event.observation;
    let url = obs.offer_url();
    let description = format!(
        "[{}](<{}>)\n{}",
        line.replace('[', "\\[").replace(']', "\\]"),
        url,
        location
    );
    json!({"embeds":[{"title":title,"description":description,"color":if obs.status == crate::model::Availability::Available {0x2ecc71} else {0xe74c3c}}],"allowed_mentions":{"parse":[]}})
}

fn telegram_event(event: &Event, language: &str) -> String {
    let (title, line, location) = event_text(event, language);
    format!(
        "<b>{}</b>\n<a href=\"{}\">{}</a>\n{}",
        escape_html(&title),
        escape_html(&event.observation.offer_url()),
        escape_html(&line),
        escape_html(&location)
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
            deliver(
                client,
                url,
                discord_payload(event, &config.discord_language),
                config.dry_run,
            )
            .await
        }
        Target::Telegram(chat) => {
            let Some(token) = &config.telegram else {
                return Ok(());
            };
            telegram_notification(
                client,
                token,
                chat,
                &telegram_event(event, &config.telegram_language),
                config.dry_run,
            )
            .await
        }
    }
}

async fn telegram_notification(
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
        telegram_notification_body(chat, text),
        dry_run,
    )
    .await
}

fn telegram_notification_body(chat: i64, text: &str) -> Value {
    json!({"chat_id":chat,"text":text,"parse_mode":"HTML","link_preview_options":{"is_disabled":true}})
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
                .find(|e| {
                    config.enabled_plan(&e.observation.key.plan)
                        && matches!(e.target, Target::Telegram(_)) == telegram
                })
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
    use crate::model::{Availability, Key, Observation};
    use std::{
        io::{Read, Write},
        net::TcpListener,
    };

    #[test]
    fn discord_embeds_show_full_model_and_localized_details() {
        let event = Event {
            id: 1,
            target: Target::Discord,
            observation: Observation {
                key: Key {
                    subsidiary: "FR".into(),
                    plan: "vps-2027-model2".into(),
                    code: "ca-east-bhs".into(),
                    system: "windows".into(),
                    remote_storage: false,
                    variant: String::new(),
                },
                name: "VPS-2 2027".into(),
                center: "BHS".into(),
                status: Availability::Available,
            },
            detected: time::OffsetDateTime::UNIX_EPOCH,
            initial: false,
            subsidiaries: vec!["FR".into(), "CA".into()],
            show_system: Some(false),
            show_storage: Some(false),
            show_subsidiaries: Some(false),
        };
        let french = discord_payload(&event, "fr");
        let english = discord_payload(&event, "en");
        assert_eq!(french["embeds"][0]["title"], "VPS OVHcloud — disponible");
        assert_eq!(english["embeds"][0]["title"], "OVHcloud VPS — available");
        for payload in [&french, &english] {
            let embed = &payload["embeds"][0];
            let text = embed["description"].as_str().unwrap();
            assert!(text.contains("VPS-2 2027"));
            assert!(text.contains("Beauharnois [BHS] (ca-east)"));
            assert!(text.contains("vps-2027-model2"));
            assert!(!text.contains("WINDOWS"));
            assert!(embed.get("url").is_none());
        }
        let telegram = telegram_event(&event, "fr");
        assert!(telegram.contains("<a href="));
        assert!(telegram.contains("Beauharnois [BHS]"));
        for language in ["fr", "en"] {
            for status in [Availability::Available, Availability::Unavailable] {
                let mut sample = event.clone();
                sample.observation.status = status;
                let text = telegram_event(&sample, language);
                let body = telegram_notification_body(123, &text);
                let expected = match (language, status) {
                    ("fr", Availability::Available) => "VPS OVHcloud — disponible",
                    ("fr", Availability::Unavailable) => "VPS OVHcloud — indisponible",
                    (_, Availability::Available) => "OVHcloud VPS — available",
                    _ => "OVHcloud VPS — unavailable",
                };
                assert_eq!(body["parse_mode"], "HTML");
                assert_eq!(body["chat_id"], 123);
                assert!(text.contains(expected));
                assert!(text.contains("Beauharnois [BHS] (ca-east)"));
                assert!(text.contains("/vps/configurator/?planCode=vps-2027-model2"));
                assert!(text.contains("00:00:00 UTC"));
                let embed = discord_payload(&sample, language);
                assert_eq!(embed["embeds"][0]["title"], expected);
            }
        }
        let mut special = event.clone();
        let mut kimsufi = event.clone();
        kimsufi.observation.key.plan = "kimsufi:24sk10".into();
        kimsufi.observation.key.variant = "24sk10.ram-32g.disk-2x2tb".into();
        kimsufi.observation.key.system = "baremetal".into();
        kimsufi.observation.name = "KS-1".into();
        for language in ["fr", "en"] {
            for status in [Availability::Available, Availability::Unavailable] {
                kimsufi.observation.status = status;
                let text = telegram_event(&kimsufi, language);
                let discord = discord_payload(&kimsufi, language);
                let expected = match (language, status) {
                    ("fr", Availability::Available) => "Kimsufi OVHcloud — disponible",
                    ("fr", _) => "Kimsufi OVHcloud — indisponible",
                    (_, Availability::Available) => "OVHcloud Kimsufi — available",
                    _ => "OVHcloud Kimsufi — unavailable",
                };
                assert!(text.contains(expected));
                assert_eq!(discord["embeds"][0]["title"], expected);
                assert!(text.contains("ram-32g.disk-2x2tb"));
                assert!(!text.contains("BAREMETAL"));
                assert!(text.contains("planCode=24sk10"));
            }
        }
        for (plan, name) in [
            ("sys:p", "So you Start"),
            ("rise:p", "Rise"),
            ("advance:p", "Advance"),
            ("game:p", "Game"),
            ("scale:p", "Scale"),
            ("high-grade:p", "High Grade"),
            ("infra:p", "Infrastructure"),
            ("other-dedicated:p", "Bare Metal"),
        ] {
            let mut dedicated = kimsufi.clone();
            dedicated.observation.key.plan = plan.into();
            dedicated.show_storage = Some(true);
            dedicated.observation.status = Availability::Available;
            for (language, expected) in [
                ("fr", format!("{name} OVHcloud — disponible")),
                ("en", format!("OVHcloud {name} — available")),
            ] {
                let text = telegram_event(&dedicated, language);
                assert!(text.contains(&expected));
                assert_eq!(
                    discord_payload(&dedicated, language)["embeds"][0]["title"],
                    expected
                );
                assert!(!text.contains("BAREMETAL"));
                assert!(!text.contains("stockage local"));
                assert!(!text.contains("local storage"));
            }
        }
        special.observation.name = "VPS <3 & \"4\"".into();
        let text = telegram_event(&special, "fr");
        assert!(text.contains("VPS &lt;3 &amp; &quot;4&quot;"));
        let mut different = event.clone();
        different.show_system = Some(true);
        assert!(telegram_event(&different, "en").contains("WINDOWS"));
        different.observation.key.code = "ap-southeast-sgp".into();
        different.observation.key.subsidiary = "SG".into();
        let english = telegram_event(&different, "en");
        let french = telegram_event(&different, "fr");
        assert!(english.contains("Singapore [SGP] (ap-southeast)"));
        assert!(french.contains("Singapour [SGP] (ap-southeast)"));
        assert!(english.contains("en-sg/vps/configurator/?planCode=vps-2027-model2"));
        different.show_storage = Some(true);
        different.show_subsidiaries = Some(true);
        assert!(telegram_event(&different, "fr").contains("stockage local"));
        assert!(telegram_event(&different, "en").contains("local storage"));
        let mut unavailable = event.clone();
        unavailable.observation.status = Availability::Unavailable;
        assert_eq!(
            discord_payload(&unavailable, "fr")["embeds"][0]["title"],
            "VPS OVHcloud — indisponible"
        );
    }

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
