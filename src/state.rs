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
#[serde(default)]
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
    kimsufi_path: Option<PathBuf>,
    dedicated_path: Option<PathBuf>,
    bot_path: Option<PathBuf>,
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
            kimsufi_path: None,
            dedicated_path: None,
            bot_path: None,
            data,
        })
    }

    pub fn open_split(path: &Path, kimsufi_path: &Path) -> Result<Self, String> {
        if std::path::absolute(path).map_err(|e| e.to_string())?
            == std::path::absolute(kimsufi_path).map_err(|e| e.to_string())?
        {
            return Err("VPS and Kimsufi state files must be different".into());
        }
        let mut store = Self::open(path)?;
        let secondary = Self::open(kimsufi_path)?.data;
        if secondary.observations.iter().any(|o| !o.is_kimsufi())
            || secondary.queue.iter().any(|e| !e.observation.is_kimsufi())
        {
            return Err("Kimsufi state file contains another catalog; keep the old combined file as STATE_FILE".into());
        }
        store.merge_catalog(secondary)?;
        store.kimsufi_path = Some(kimsufi_path.to_owned());
        Ok(store)
    }

    fn merge_catalog(&mut self, secondary: State) -> Result<(), String> {
        let store = self;
        // Dedicated records take priority over legacy combined observations.
        let mut observations: BTreeMap<_, _> = store
            .data
            .observations
            .drain(..)
            .map(|o| (o.key.clone(), o))
            .collect();
        for observation in secondary.observations {
            observations.insert(observation.key.clone(), observation);
        }
        store.data.observations = observations.into_values().collect();
        store.data.next_id = store.data.next_id.max(secondary.next_id);
        for event in secondary.queue {
            if !store.data.queue.iter().any(|e| {
                e.id == event.id
                    && e.target == event.target
                    && e.observation == event.observation
                    && e.detected == event.detected
            }) {
                store.data.queue.push(event);
            }
        }
        store.data.next_id = store
            .data
            .queue
            .iter()
            .map(|e| e.id)
            .max()
            .unwrap_or(0)
            .max(store.data.next_id);
        let mut ids = std::collections::BTreeSet::new();
        for event in &mut store.data.queue {
            if !ids.insert(event.id) {
                store.data.next_id = store
                    .data
                    .next_id
                    .checked_add(1)
                    .ok_or("notification ID overflow")?;
                event.id = store.data.next_id;
                ids.insert(event.id);
            }
        }
        Ok(())
    }

    pub fn open_catalogs(
        path: &Path,
        kimsufi_path: &Path,
        bot_path: &Path,
    ) -> Result<Self, String> {
        let absolute = std::path::absolute(bot_path).map_err(|e| e.to_string())?;
        if absolute == std::path::absolute(path).map_err(|e| e.to_string())?
            || absolute == std::path::absolute(kimsufi_path).map_err(|e| e.to_string())?
        {
            return Err("Bot settings and catalog files must be different".into());
        }
        let mut store = Self::open_split(path, kimsufi_path)?;
        if bot_path.exists() {
            let common = Self::open(bot_path)?.data;
            if !common.observations.is_empty() || !common.queue.is_empty() {
                return Err("Bot settings file must not contain catalog observations".into());
            }
            store.data.chats = common.chats;
            store.data.update_offset = common.update_offset;
            store.data.next_id = store.data.next_id.max(common.next_id);
        }
        store.bot_path = Some(bot_path.to_owned());
        Ok(store)
    }

    pub fn with_dedicated(mut self, path: &Path) -> Result<Self, String> {
        let absolute = std::path::absolute(path).map_err(|e| e.to_string())?;
        for other in std::iter::once(&self.path)
            .chain(self.kimsufi_path.iter())
            .chain(self.bot_path.iter())
        {
            if absolute == std::path::absolute(other).map_err(|e| e.to_string())? {
                return Err("Dedicated state file must be different".into());
            }
        }
        let secondary = Self::open(path)?.data;
        if secondary
            .observations
            .iter()
            .any(|o| !o.is_dedicated() || o.is_kimsufi())
            || secondary
                .queue
                .iter()
                .any(|e| !e.observation.is_dedicated() || e.observation.is_kimsufi())
        {
            return Err("Dedicated state file contains another catalog".into());
        }
        self.merge_catalog(secondary)?;
        self.dedicated_path = Some(path.to_owned());
        Ok(self)
    }

    pub fn commit(&mut self, data: State) -> Result<(), String> {
        if let Some(path) = &self.kimsufi_path {
            let secondary = State {
                observations: data
                    .observations
                    .iter()
                    .filter(|o| o.is_kimsufi())
                    .cloned()
                    .collect(),
                queue: data
                    .queue
                    .iter()
                    .filter(|e| e.observation.is_kimsufi())
                    .cloned()
                    .collect(),
                next_id: data.next_id,
                ..State::default()
            };
            // Write the destination before removing legacy records from the primary file.
            if !secondary.observations.is_empty() || !secondary.queue.is_empty() || path.exists() {
                persist(path, &secondary)?;
            }
            let mut primary = data.clone();
            primary.observations.retain(|o| !o.is_kimsufi());
            primary.queue.retain(|e| !e.observation.is_kimsufi());
            if let Some(path) = &self.dedicated_path {
                let separate = State {
                    observations: data
                        .observations
                        .iter()
                        .filter(|o| o.is_dedicated() && !o.is_kimsufi())
                        .cloned()
                        .collect(),
                    queue: data
                        .queue
                        .iter()
                        .filter(|e| e.observation.is_dedicated() && !e.observation.is_kimsufi())
                        .cloned()
                        .collect(),
                    next_id: data.next_id,
                    ..State::default()
                };
                if !separate.observations.is_empty() || !separate.queue.is_empty() || path.exists()
                {
                    persist(path, &separate)?;
                }
                primary.observations.retain(|o| !o.is_dedicated());
                primary.queue.retain(|e| !e.observation.is_dedicated());
            }
            if let Some(settings_path) = &self.bot_path {
                let common = State {
                    chats: data.chats.clone(),
                    update_offset: data.update_offset,
                    next_id: data.next_id,
                    ..State::default()
                };
                persist(settings_path, &common)?;
                primary.chats.clear();
                primary.update_offset = 0;
            }
            persist(&self.path, &primary)?;
        } else {
            persist(&self.path, &data)?;
        }
        self.data = data;
        Ok(())
    }
}

fn persist(path: &Path, data: &State) -> Result<(), String> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temp = sidecar(path, ".tmp");
    let bytes = serde_json::to_vec(data).map_err(|e| e.to_string())?;
    {
        let mut file = std::fs::File::create(&temp).map_err(|e| e.to_string())?;
        file.write_all(&bytes).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
    }
    std::fs::rename(&temp, path).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    std::fs::File::open(parent)
        .and_then(|f| f.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(())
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
            let notify = config.enabled_plan(&obs.key.plan)
                && if initial {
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
            vps: true,
            kimsufi: false,
            dedicated: Vec::new(),
            dedicated_path: "unused-dedicated".into(),
            kimsufi_path: "unused-kimsufi".into(),
            bot_path: "unused-config".into(),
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

    #[test]
    fn additional_ranges_are_independently_enabled() {
        let mut config = config();
        config.vps = false;
        config.dedicated = vec!["rise".into(), "scale".into()];
        assert!(config.enabled_plan("rise:p"));
        assert!(config.enabled_plan("scale:p"));
        assert!(!config.enabled_plan("sys:p"));
        assert!(!config.enabled_plan("game:p"));
        assert!(!config.enabled_plan("kimsufi:p"));
        assert!(!config.enabled_plan("p"));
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
    fn additional_catalogs_keep_their_own_volume() {
        let root = std::env::temp_dir().join(format!(
            "vps-dedicated-{}-{}",
            std::process::id(),
            OffsetDateTime::now_utc().unix_timestamp_nanos()
        ));
        let primary = root.join("vps/state.json");
        let secondary = root.join("kimsufi/state.json");
        let dedicated = root.join("dedicated/state.json");
        let settings = root.join("config/bot-state.json");
        let mut c = config();
        c.kimsufi = true;
        c.initial = true;
        c.dedicated = vec!["rise".into(), "scale".into()];
        let mut data = State::default();
        data.initialize(&c);
        let mut ks = obs(Availability::Available);
        ks.key.plan = "kimsufi:p".into();
        let mut rise = obs(Availability::Available);
        rise.key.plan = "rise:p".into();
        let mut scale = obs(Availability::Available);
        scale.key.plan = "scale:p".into();
        data.apply(vec![obs(Availability::Available), ks, rise, scale], &c);
        let mut store = Store::open_catalogs(&primary, &secondary, &settings)
            .unwrap()
            .with_dedicated(&dedicated)
            .unwrap();
        store.commit(data).unwrap();
        assert_eq!(Store::open(&primary).unwrap().data.observations.len(), 1);
        assert_eq!(Store::open(&secondary).unwrap().data.observations.len(), 1);
        assert_eq!(Store::open(&dedicated).unwrap().data.observations.len(), 2);
        c.dedicated.clear();
        let mut reopened = Store::open_catalogs(&primary, &secondary, &settings)
            .unwrap()
            .with_dedicated(&dedicated)
            .unwrap();
        let mut disabled = reopened.data.clone();
        disabled.initialize(&c);
        reopened.commit(disabled).unwrap();
        assert_eq!(reopened.data.observations.len(), 4);
        assert_eq!(reopened.data.queue.len(), 8);
        assert_eq!(
            reopened
                .data
                .queue
                .iter()
                .map(|e| e.id)
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            8
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn common_bot_settings_migrate_and_survive_catalog_switches() {
        let root = std::env::temp_dir().join(format!(
            "vps-common-{}-{}",
            std::process::id(),
            OffsetDateTime::now_utc().unix_timestamp_nanos()
        ));
        let primary = root.join("vps/state.json");
        let secondary = root.join("kimsufi/state.json");
        let settings = root.join("config/bot-state.json");
        let mut c = config();
        c.kimsufi = true;
        c.initial = true;
        let mut data = State::default();
        data.initialize(&c);
        data.update_offset = 42;
        let mut ks = obs(Availability::Available);
        ks.key.plan = "kimsufi:p".into();
        data.apply(vec![obs(Availability::Available), ks], &c);
        Store::open(&primary).unwrap().commit(data).unwrap();
        let mut migrated = Store::open_catalogs(&primary, &secondary, &settings).unwrap();
        migrated.commit(migrated.data.clone()).unwrap();
        let common = Store::open(&settings).unwrap().data;
        assert_eq!(common.update_offset, 42);
        assert_eq!(common.chats.len(), 1);
        assert!(common.observations.is_empty() && common.queue.is_empty());
        assert!(Store::open(&primary).unwrap().data.chats.is_empty());
        assert!(Store::open(&secondary).unwrap().data.chats.is_empty());
        let mut changed = migrated.data.clone();
        changed.chats.get_mut(&123).unwrap().watching = false;
        migrated.commit(changed).unwrap();
        c.vps = false;
        c.kimsufi = false;
        let mut reopened = Store::open_catalogs(&primary, &secondary, &settings).unwrap();
        let mut disabled = reopened.data.clone();
        disabled.initialize(&c);
        reopened.commit(disabled).unwrap();
        assert!(!reopened.data.chats[&123].watching);
        assert_eq!(reopened.data.update_offset, 42);
        assert_eq!(reopened.data.observations.len(), 2);
        assert_eq!(reopened.data.queue.len(), 4);
        assert!(Store::open_catalogs(&primary, &secondary, &primary).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn migrates_legacy_state_into_two_files_and_preserves_notification_ids() {
        let root = std::env::temp_dir().join(format!(
            "vps-split-{}-{}",
            std::process::id(),
            OffsetDateTime::now_utc().unix_timestamp_nanos()
        ));
        let primary = root.join("vps/state.json");
        let secondary = root.join("kimsufi/state.json");
        let mut config = config();
        config.kimsufi = true;
        config.initial = true;
        let vps = obs(Availability::Available);
        let mut kimsufi = vps.clone();
        kimsufi.key.plan = "kimsufi:p".into();
        kimsufi.key.variant = "ram.disk".into();
        kimsufi.key.system = "baremetal".into();
        let mut legacy = Store::open(&primary).unwrap();
        let mut data = legacy.data.clone();
        data.initialize(&config);
        data.apply(vec![vps, kimsufi], &config);
        legacy.commit(data).unwrap();
        assert_eq!(legacy.data.queue.len(), 4);
        let mut split = Store::open_split(&primary, &secondary).unwrap();
        split.commit(split.data.clone()).unwrap();
        let a = Store::open(&primary).unwrap();
        let mut b = Store::open(&secondary).unwrap();
        assert_eq!(a.data.observations.len(), 1);
        assert!(!a.data.observations[0].is_kimsufi());
        assert_eq!(b.data.observations.len(), 1);
        assert!(b.data.observations[0].is_kimsufi());
        assert_eq!(a.data.chats.len(), 1);
        assert!(b.data.chats.is_empty());
        // Restoring independently backed-up volumes must not create colliding queue IDs.
        let mut changed = b.data.clone();
        changed.queue[0].id = a.data.queue[0].id;
        b.commit(changed).unwrap();
        let loaded = Store::open_split(&primary, &secondary).unwrap();
        assert_eq!(loaded.data.queue.len(), 4);
        assert_eq!(loaded.data.observations.len(), 2);
        let ids: std::collections::BTreeSet<_> = loaded.data.queue.iter().map(|e| e.id).collect();
        assert_eq!(ids.len(), 4);
        assert!(loaded.data.next_id >= *ids.last().unwrap());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn catalog_switches_are_independent_and_do_not_erase_pending_alerts() {
        let mut config = config();
        config.initial = true;
        let mut kimsufi = obs(Availability::Available);
        kimsufi.key.plan = "kimsufi:p".into();
        for (vps, ks) in [(true, false), (false, true), (true, true), (false, false)] {
            config.vps = vps;
            config.kimsufi = ks;
            assert_eq!(config.enabled_plan("vps-2027-model2"), vps);
            assert_eq!(config.enabled_plan("kimsufi:p"), ks);
            let mut state = State::default();
            state.initialize(&config);
            state.apply(vec![obs(Availability::Available), kimsufi.clone()], &config);
            assert_eq!(state.queue.len(), 2 * (usize::from(vps) + usize::from(ks)));
            let pending = state.queue.len();
            config.vps = false;
            config.kimsufi = false;
            state.initialize(&config);
            assert_eq!(state.queue.len(), pending);
            assert!(
                !state
                    .queue
                    .iter()
                    .any(|e| config.enabled_plan(&e.observation.key.plan))
            );
        }
    }

    #[test]
    fn failed_kimsufi_migration_keeps_the_original_combined_file() {
        let root = std::env::temp_dir().join(format!(
            "vps-migration-{}-{}",
            std::process::id(),
            OffsetDateTime::now_utc().unix_timestamp_nanos()
        ));
        let primary = root.join("vps.json");
        let secondary = root.join("ks.json");
        let mut legacy = Store::open(&primary).unwrap();
        let mut data = State::default();
        let mut kimsufi = obs(Availability::Available);
        kimsufi.key.plan = "kimsufi:p".into();
        data.observations.push(kimsufi);
        legacy.commit(data).unwrap();
        let original = std::fs::read(&primary).unwrap();
        let mut split = Store::open_split(&primary, &secondary).unwrap();
        std::fs::create_dir_all(&secondary).unwrap();
        assert!(split.commit(split.data.clone()).is_err());
        assert_eq!(std::fs::read(&primary).unwrap(), original);
        std::fs::remove_dir_all(root).unwrap();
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
