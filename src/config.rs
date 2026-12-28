use serde::{Deserialize, Serialize};
use std::{env, path::PathBuf, time::Duration};

pub const SUBSIDIARIES: &[&str] = &[
    "CZ", "DE", "ES", "EU", "FI", "FR", "GB", "IE", "IT", "LT", "MA", "NL", "PL", "PT", "SN", "TN",
    "ASIA", "AU", "CA", "IN", "QC", "SG", "WE", "WS", "US",
];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Filters {
    pub models: Vec<String>,
    pub centers: Vec<String>,
    pub regions: Vec<String>,
    pub systems: Vec<String>,
    pub subsidiaries: Vec<String>,
}

pub fn list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|x| !x.is_empty() && !x.eq_ignore_ascii_case("all") && *x != "*")
        .map(str::to_lowercase)
        .collect()
}

fn get(key: &str) -> Option<String> {
    env::var(key).ok().filter(|s| !s.trim().is_empty())
}

fn fallback(primary: &str, legacy: &str) -> Vec<String> {
    get(primary)
        .or_else(|| get(legacy))
        .map_or_else(Vec::new, |v| list(&v))
}

fn as_bool(key: &str, default: bool) -> Result<bool, String> {
    match get(key).as_deref() {
        None => Ok(default),
        Some("true" | "1" | "yes") => Ok(true),
        Some("false" | "0" | "no") => Ok(false),
        Some(_) => Err(format!("Invalid boolean for {key}")),
    }
}

fn seconds(key: &str, default: u64, minimum: u64) -> Result<Duration, String> {
    let n = get(key)
        .map_or(Ok(default), |v| v.parse::<u64>())
        .map_err(|_| format!("Invalid {key}"))?;
    if n < minimum || n > 86400 {
        return Err(format!("{key} must be in {minimum}..=86400"));
    }
    Ok(Duration::from_secs(n))
}

pub fn matches(values: &[String], value: &str) -> bool {
    values.is_empty() || values.iter().any(|x| x.eq_ignore_ascii_case(value))
}

impl Filters {
    pub fn selects_plan(&self, plan: &str) -> bool {
        let alias = plan
            .rsplit_once("-model")
            .map(|(_, number)| format!("vps-{number}"));
        matches(&self.models, plan) || alias.is_some_and(|m| matches(&self.models, &m))
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.systems.iter().any(|s| s != "linux" && s != "windows") {
            return Err("Systems must be linux or windows".into());
        }
        if self
            .subsidiaries
            .iter()
            .any(|s| !SUBSIDIARIES.iter().any(|v| v.eq_ignore_ascii_case(s)))
        {
            return Err("Unknown OVH subsidiary".into());
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct Config {
    pub dedicated: Vec<String>,
    pub dedicated_path: PathBuf,
    pub vps: bool,
    pub kimsufi: bool,
    pub kimsufi_path: PathBuf,
    pub bot_path: PathBuf,
    pub discord_language: String,
    pub telegram_language: String,
    pub discord: Option<String>,
    pub telegram: Option<String>,
    pub chat: Option<i64>,
    pub allowed_chats: Vec<i64>,
    pub allowed_users: Vec<i64>,
    pub filters: Filters,
    pub interval: Duration,
    pub refresh: Duration,
    pub path: PathBuf,
    pub initial: bool,
    pub appearance: bool,
    pub disappearance: bool,
    pub autostart: bool,
    pub dry_run: bool,
}

fn ids(key: &str) -> Result<Vec<i64>, String> {
    get(key).map_or_else(
        || Ok(Vec::new()),
        |v| {
            v.split(',')
                .map(|x| x.trim().parse().map_err(|_| format!("Invalid ID in {key}")))
                .collect()
        },
    )
}

impl Config {
    pub fn enabled_plan(&self, plan: &str) -> bool {
        if let Some((range, _)) = plan.split_once(':') {
            return if range == "kimsufi" {
                self.kimsufi
            } else {
                self.dedicated.iter().any(|r| r == range)
            };
        }
        self.vps
    }

    pub fn authorized_chat(&self, chat: i64) -> bool {
        self.allowed_chats.contains(&chat) || (chat > 0 && self.allowed_users.contains(&chat))
    }

    pub fn load() -> Result<Self, String> {
        let _ = dotenvy::from_path("config/.env");
        let _ = dotenvy::dotenv();
        let language = get("NOTIFICATION_LANGUAGE")
            .unwrap_or_else(|| "en".into())
            .to_lowercase();
        if language != "en" && language != "fr" {
            return Err("NOTIFICATION_LANGUAGE must be en or fr".into());
        }
        let discord_language = get("DISCORD_LANGUAGE")
            .unwrap_or_else(|| language.clone())
            .to_lowercase();
        let telegram_language = get("TELEGRAM_LANGUAGE")
            .unwrap_or_else(|| language.clone())
            .to_lowercase();
        if !["en", "fr"].contains(&discord_language.as_str())
            || !["en", "fr"].contains(&telegram_language.as_str())
        {
            return Err("DISCORD_LANGUAGE and TELEGRAM_LANGUAGE must be en or fr".into());
        }
        let discord = get("DISCORD_WEBHOOK");
        let telegram = get("TELEGRAM_BOT_TOKEN");
        let dry_run = as_bool("DRY_RUN", false)?;
        if !dry_run && discord.is_none() && telegram.is_none() {
            return Err("Configure at least one notification channel or DRY_RUN=true".into());
        }
        if let Some(url) = &discord {
            let parsed = reqwest::Url::parse(url).map_err(|_| "Invalid DISCORD_WEBHOOK")?;
            if parsed.scheme() != "https"
                || !matches!(parsed.host_str(), Some("discord.com" | "discordapp.com"))
                || !parsed.path().starts_with("/api/webhooks/")
            {
                return Err("Invalid Discord webhook origin/path".into());
            }
        }
        let chat = get("TELEGRAM_CHAT_ID")
            .map(|v| v.parse::<i64>().map_err(|_| "Invalid TELEGRAM_CHAT_ID"))
            .transpose()?;
        let mut allowed_chats = ids("TELEGRAM_ALLOWED_CHAT_IDS")?;
        if let Some(chat) = chat
            && !allowed_chats.contains(&chat)
        {
            allowed_chats.push(chat);
        }
        let allowed_users = ids("TELEGRAM_ALLOWED_USER_IDS")?;
        if telegram.is_some() && allowed_chats.is_empty() && allowed_users.is_empty() {
            return Err("Telegram requires a chat or user allowlist".into());
        }
        if telegram.as_ref().is_some_and(|t| {
            !t.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | '_'))
                || !t.contains(':')
        }) {
            return Err("Invalid TELEGRAM_BOT_TOKEN".into());
        }
        let filters = Filters {
            models: fallback("WATCHED_MODELS", "OVH_PLAN_CODE"),
            systems: fallback("WATCHED_SYSTEMS", "OVH_OS"),
            subsidiaries: fallback("OVH_SUBSIDIARIES", "OVH_SUBSIDIARY"),
            centers: get("WATCHED_DATACENTERS").map_or_else(Vec::new, |v| list(&v)),
            regions: get("WATCHED_REGIONS").map_or_else(Vec::new, |v| list(&v)),
        };
        filters.validate()?;
        let mut dedicated = Vec::new();
        for (range, setting) in [
            ("sys", "ENABLE_SO_YOU_START"),
            ("rise", "ENABLE_RISE"),
            ("advance", "ENABLE_ADVANCE"),
            ("game", "ENABLE_GAME"),
            ("scale", "ENABLE_SCALE"),
            ("high-grade", "ENABLE_HIGH_GRADE"),
            ("other-dedicated", "ENABLE_OTHER_DEDICATED"),
        ] {
            if as_bool(setting, false)? {
                dedicated.push(range.to_owned());
            }
        }
        Ok(Self {
            dedicated,
            dedicated_path: get("DEDICATED_STATE_FILE")
                .map_or_else(|| PathBuf::from("data-dedicated/state.json"), PathBuf::from),
            vps: as_bool("ENABLE_VPS", true)?,
            kimsufi: as_bool("ENABLE_KIMSUFI", false)?,
            kimsufi_path: get("KIMSUFI_STATE_FILE")
                .map_or_else(|| PathBuf::from("data-kimsufi/state.json"), PathBuf::from),
            bot_path: get("BOT_STATE_FILE")
                .map_or_else(|| PathBuf::from("config/bot-state.json"), PathBuf::from),
            discord_language,
            telegram_language,
            discord,
            telegram,
            chat,
            allowed_chats,
            allowed_users,
            filters,
            dry_run,
            interval: seconds("CHECK_INTERVAL_SECONDS", 120, 30)?,
            refresh: seconds("CATALOG_REFRESH_SECONDS", 21600, 300)?,
            path: get("STATE_FILE").map_or_else(|| PathBuf::from("data/state.json"), PathBuf::from),
            initial: as_bool("NOTIFY_INITIAL", false)?,
            appearance: as_bool("NOTIFY_APPEARANCE", true)?,
            disappearance: as_bool("NOTIFY_DISAPPEARANCE", true)?,
            autostart: as_bool("AUTO_START", true)?,
        })
    }
}
