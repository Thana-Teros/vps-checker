use crate::{
    config::{Config, Filters},
    model::{Availability, Key, Observation},
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};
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
    pub detected: DateTime<Utc>,
    pub initial: bool,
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

    fn enqueue(&mut self, target: Target, obs: &Observation, initial: bool, now: DateTime<Utc>) {
        self.next_id = self.next_id.saturating_add(1);
        self.queue.push(Event {
            id: self.next_id,
            target,
            observation: obs.clone(),
            detected: now,
            initial,
        });
    }

    pub fn apply(&mut self, observations: Vec<Observation>, config: &Config) {
        let mut previous: BTreeMap<Key, Observation> = std::mem::take(&mut self.observations)
            .into_iter()
            .map(|o| (o.key.clone(), o))
            .collect();
        let now = Utc::now();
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn config() -> Config {
        Config {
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
}
