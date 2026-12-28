use crate::{
    config::{Config, Filters},
    model::{Availability, Key, Observation},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};
use time::OffsetDateTime;
use tokio::sync::Mutex;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Target {
    Discord,
    Telegram(i64),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub id: u64,
    pub target: Target,
    pub observation: Observation,
    #[serde(with = "time::serde::rfc3339")]
    pub detected: OffsetDateTime,
    pub initial: bool,
    #[serde(default)]
    pub subsidiaries: Vec<String>,
    #[serde(default)]
    pub show_system: Option<bool>,
    #[serde(default)]
    pub show_storage: Option<bool>,
    #[serde(default)]
    pub show_subsidiaries: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Chat {
    pub filters: Filters,
    pub watching: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct State {
    pub observations: Vec<Observation>,
    pub queue: Vec<Event>,
    pub chats: BTreeMap<i64, Chat>,
    pub update_offset: i64,
    pub next_id: u64,
}

pub type Shared = Arc<Mutex<Store>>;

pub struct Store {
    path: PathBuf,
    pub data: State,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self, String> {
        let data = match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| "invalid persisted state; inspect the state file")?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => State::default(),
            Err(e) => return Err(format!("cannot read state: {e}")),
        };
        Ok(Self {
            path: path.to_owned(),
            data,
        })
    }

    pub fn commit(&mut self, data: State) -> Result<(), String> {
        let parent = self
            .path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let temp = sidecar(&self.path, ".tmp");
        let bytes = serde_json::to_vec(&data).map_err(|e| e.to_string())?;
        {
            let mut file = std::fs::File::create(&temp).map_err(|e| e.to_string())?;
            file.write_all(&bytes).map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
        }
        std::fs::rename(&temp, &self.path).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        std::fs::File::open(parent)
            .and_then(|f| f.sync_all())
            .map_err(|e| e.to_string())?;
        self.data = data;
        Ok(())
    }
}

pub fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

impl State {
    pub fn initialize(&mut self, config: &Config) {
        self.chats.retain(|id, _| config.authorized_chat(*id));
        self.queue.retain(|event| match event.target {
            Target::Telegram(id) => config.authorized_chat(id),
            Target::Discord => true,
        });
        if let Some(chat) = config.chat {
            self.chats.entry(chat).or_insert_with(|| Chat {
                filters: config.filters.clone(),
                watching: config.autostart,
            });
        }
    }

    fn enqueue(&mut self, target: Target, obs: &Observation, initial: bool, now: OffsetDateTime) {
        if let Some(event) = self
            .queue
            .iter_mut()
            .rev()
            .take_while(|event| event.detected == now)
            .find(|event| {
                let key = &event.observation.key;
                event.target == target
                    && event.initial == initial
                    && event.observation.status == obs.status
                    && key.variant == obs.key.variant
                    && key.plan == obs.key.plan
                    && key.code == obs.key.code
                    && key.remote_storage == obs.key.remote_storage
            })
        {
            if !event.subsidiaries.contains(&obs.key.subsidiary) {
                event.subsidiaries.push(obs.key.subsidiary.clone());
            }
            return;
        }
        self.next_id = self.next_id.saturating_add(1);
        self.queue.push(Event {
            id: self.next_id,
            target,
            observation: obs.clone(),
            detected: now,
            initial,
            subsidiaries: vec![obs.key.subsidiary.clone()],
            show_system: None,
            show_storage: None,
            show_subsidiaries: None,
        });
    }

    pub fn apply(&mut self, observations: Vec<Observation>, config: &Config) {
        let mut previous: BTreeMap<Key, Observation> = std::mem::take(&mut self.observations)
            .into_iter()
            .map(|o| (o.key.clone(), o))
            .collect();
        let now = OffsetDateTime::now_utc();
        for obs in observations {
            let old = previous.get(&obs.key);
            let initial = old.is_none();
            let changed = old.is_some_and(|o| o.status != obs.status);
            let notify = if initial {
                config.initial && obs.status == Availability::Available
            } else {
                changed
                    && match obs.status {
                        Availability::Available => config.appearance,
                        Availability::Unavailable => config.disappearance,
                    }
            };
            if notify {
                if config.discord.is_some() && config.autostart && obs.selected(&config.filters) {
                    self.enqueue(Target::Discord, &obs, initial, now);
                }
                if config.telegram.is_some() {
                    let recipients: Vec<_> = self
                        .chats
                        .iter()
                        .filter(|(_, c)| c.watching && obs.selected(&c.filters))
                        .map(|(id, _)| *id)
                        .collect();
                    for recipient in recipients {
                        self.enqueue(Target::Telegram(recipient), &obs, initial, now);
                    }
                }
            }
            previous.insert(obs.key.clone(), obs);
        }
        self.observations = previous.into_values().collect();
        for event in &mut self.queue {
            if event.detected != now {
                continue;
            }
            let key = &event.observation.key;
            let subsidiaries = if event.subsidiaries.is_empty() {
                vec![key.subsidiary.as_str()]
            } else {
                event.subsidiaries.iter().map(String::as_str).collect()
            };
            event.show_system = Some(subsidiaries.iter().any(|subsidiary| {
                let counterpart = self.observations.iter().find(|item| {
                    item.key.subsidiary == *subsidiary
                        && item.key.plan == key.plan
                        && item.key.code == key.code
                        && item.key.remote_storage == key.remote_storage
                        && item.key.system != key.system
                });
                counterpart.is_none_or(|item| item.status != event.observation.status)
            }));
            event.show_storage = Some(self.observations.iter().any(|item| {
                item.key.subsidiary == key.subsidiary
                    && item.key.plan == key.plan
                    && item.key.code == key.code
                    && item.key.system == key.system
                    && item.key.remote_storage != key.remote_storage
                    && item.status != event.observation.status
            }));
            event.show_subsidiaries = Some(self.observations.iter().any(|item| {
                item.key.subsidiary != key.subsidiary
                    && item.key.variant == key.variant
                    && item.key.plan == key.plan
                    && item.key.code == key.code
                    && item.key.system == key.system
                    && item.key.remote_storage == key.remote_storage
                    && item.status != event.observation.status
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn config() -> Config {
        Config {
            kimsufi: false,
            discord_language: "en".into(),
            telegram_language: "en".into(),
            discord: Some("fake".into()),
            telegram: Some("fake".into()),
            chat: Some(123),
            allowed_chats: vec![123],
            allowed_users: vec![],
            filters: Filters::default(),
            interval: Duration::from_secs(60),
            refresh: Duration::from_secs(600),
            path: "unused".into(),
            initial: false,
            appearance: true,
            disappearance: true,
            autostart: true,
            dry_run: true,
        }
    }

    fn obs(status: Availability) -> Observation {
        Observation {
            key: Key {
                subsidiary: "FR".into(),
                plan: "p".into(),
                code: "eu-west-x".into(),
                system: "linux".into(),
                remote_storage: false,
                variant: String::new(),
            },
            name: "P".into(),
            center: "X".into(),
            status,
        }
    }

    #[test]
    fn transitions_restart_missing_and_channel_modes() {
        let mut c = config();
        let mut state = State::default();
        state.initialize(&c);
        state.apply(vec![obs(Availability::Unavailable)], &c);
        assert!(state.queue.is_empty());
        state.apply(vec![], &c);
        state.apply(vec![obs(Availability::Available)], &c);
        assert_eq!(state.queue.len(), 2);
        let bytes = serde_json::to_vec(&state).unwrap();
        let mut state: State = serde_json::from_slice(&bytes).unwrap();
        state.apply(vec![obs(Availability::Available)], &c);
        assert_eq!(state.queue.len(), 2);
        state.queue.clear();
        c.telegram = None;
        state.apply(vec![obs(Availability::Unavailable)], &c);
        assert_eq!(state.queue[0].target, Target::Discord);
        state.queue.clear();
        c.discord = None;
        c.telegram = Some("fake".into());
        state.apply(vec![obs(Availability::Available)], &c);
        assert_eq!(state.queue[0].target, Target::Telegram(123));
    }

    #[test]
    fn groups_identical_subsidiary_events_but_preserves_individual_stock() {
        let mut config = config();
        config.telegram = None;
        let mut state = State::default();
        let mut a = obs(Availability::Unavailable);
        let mut b = a.clone();
        b.key.subsidiary = "CA".into();
        state.apply(vec![a.clone(), b.clone()], &config);
        a.status = Availability::Available;
        b.status = Availability::Available;
        state.apply(vec![a.clone(), b.clone()], &config);
        assert_eq!(state.queue.len(), 1);
        assert_eq!(state.queue[0].subsidiaries, vec!["FR", "CA"]);
        assert_eq!(state.observations.len(), 2);
        a.status = Availability::Unavailable;
        state.apply(vec![a], &config);
        assert_eq!(state.queue.len(), 2);
        assert_eq!(state.queue[1].subsidiaries, vec!["FR"]);
        assert!(state.observations.contains(&b));
    }

    #[test]
    fn system_is_hidden_only_when_the_other_system_has_the_same_known_stock() {
        let mut config = config();
        config.telegram = None;
        let mut state = State::default();
        let linux = obs(Availability::Unavailable);
        let mut windows = linux.clone();
        windows.key.system = "windows".into();
        state.apply(vec![linux.clone(), windows.clone()], &config);
        let mut available = linux.clone();
        available.status = Availability::Available;
        state.apply(vec![available.clone()], &config);
        assert_eq!(state.queue.last().unwrap().show_system, Some(true));
        state.queue.clear();
        windows.status = Availability::Available;
        state.apply(vec![windows], &config);
        assert_eq!(state.queue.last().unwrap().show_system, Some(false));
        state.queue.clear();
        available.status = Availability::Unavailable;
        state.apply(vec![available], &config);
        assert_eq!(state.queue.last().unwrap().show_system, Some(true));
    }

    #[test]
    fn state_file_recovers_after_restart_and_rejects_corruption() {
        let root = Path::new("target").join(format!(
            "vps-checker-test-{}-{}",
            std::process::id(),
            OffsetDateTime::now_utc().unix_timestamp_nanos()
        ));
        let path = root.join("state.json");
        let mut store = Store::open(&path).unwrap();
        let mut state = State::default();
        state.apply(vec![obs(Availability::Available)], &config());
        store.commit(state).unwrap();
        let reopened = Store::open(&path).unwrap();
        assert_eq!(reopened.data.observations.len(), 1);
        std::fs::write(&path, "invalid-json").unwrap();
        assert!(Store::open(&path).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
