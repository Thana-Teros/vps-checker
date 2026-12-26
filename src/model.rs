use crate::config::{Filters, matches};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct Key {
    pub subsidiary: String,
    pub plan: String,
    pub code: String,
    pub system: String,
    pub remote_storage: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Availability {
    Available,
    Unavailable,
}

impl Availability {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "available" => Some(Self::Available),
            "out-of-stock" | "unavailable" => Some(Self::Unavailable),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Observation {
    pub key: Key,
    pub name: String,
    pub center: String,
    pub status: Availability,
}

impl Observation {
    pub fn selected(&self, filters: &Filters) -> bool {
        let region = self
            .key
            .code
            .rsplit_once('-')
            .map_or(self.key.code.as_str(), |(prefix, _)| prefix);
        let model = self
            .key
            .plan
            .rsplit_once("-model")
            .map(|(_, number)| format!("vps-{number}"));
        (matches(&filters.models, &self.key.plan)
            || model.is_some_and(|m| matches(&filters.models, &m)))
            && (matches(&filters.centers, &self.center)
                || matches(&filters.centers, &self.key.code))
            && (matches(&filters.regions, region)
                || filters
                    .regions
                    .iter()
                    .any(|r| region.starts_with(&format!("{r}-"))))
            && matches(&filters.systems, &self.key.system)
            && matches(&filters.subsidiaries, &self.key.subsidiary)
    }

    pub fn description(&self) -> String {
        let status = match self.status {
            Availability::Available => "available",
            Availability::Unavailable => "out of stock",
        };
        let storage = if self.key.remote_storage {
            "remote"
        } else {
            "local"
        };
        format!(
            "{} ({}) | {} ({}) | {} | {} | storage: {} | {}",
            self.name,
            self.key.plan,
            self.center,
            self.key.code,
            self.key.subsidiary,
            self.key.system,
            storage,
            status
        )
    }

    pub fn offer_url(&self) -> String {
        let base = match self.key.subsidiary.as_str() {
            "US" => "https://us.ovhcloud.com/vps/",
            "CA" => "https://www.ovhcloud.com/en-ca/vps/",
            "FR" => "https://www.ovhcloud.com/fr/vps/",
            "GB" => "https://www.ovhcloud.com/en-gb/vps/",
            "AU" => "https://www.ovhcloud.com/en-au/vps/",
            "SG" | "ASIA" => "https://www.ovhcloud.com/en-sg/vps/",
            "IN" => "https://www.ovhcloud.com/en-in/vps/",
            _ => "https://www.ovhcloud.com/en/vps/",
        };
        base.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_match_legacy_names_aliases_and_regions() {
        let obs = Observation {
            key: Key {
                subsidiary: "FR".into(),
                plan: "vps-2027-model2".into(),
                code: "eu-west-gra".into(),
                system: "linux".into(),
                remote_storage: true,
            },
            name: "VPS-2".into(),
            center: "GRA".into(),
            status: Availability::Available,
        };
        let mut filters = Filters {
            models: vec!["vps-2".into()],
            centers: vec!["gra".into()],
            regions: vec!["eu".into()],
            systems: vec!["linux".into()],
            subsidiaries: vec!["fr".into()],
        };
        assert!(obs.selected(&filters));
        filters.systems = vec!["windows".into()];
        assert!(!obs.selected(&filters));
        assert!(obs.selected(&Filters::default()));
    }
}
