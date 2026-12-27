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
    pub fn region(&self) -> &str {
        self.key
            .code
            .rsplit_once('-')
            .map_or(self.key.code.as_str(), |(prefix, _)| prefix)
    }

    pub fn selected(&self, filters: &Filters) -> bool {
        let region = self.region();
        filters.selects_plan(&self.key.plan)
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
        let mut url = match reqwest::Url::parse(base) {
            Ok(url) => url,
            Err(_) => return base.to_owned(),
        };
        url.set_path(&format!("{}configurator/", url.path()));
        url.query_pairs_mut()
            .append_pair("planCode", &self.key.plan);
        url.into()
    }

    pub fn location(&self, language: &str) -> String {
        let (city, abbreviation) = match self.key.code.as_str() {
            "ca-east-bhs" => ("Beauharnois", "BHS"),
            "eu-west-gra" => ("Gravelines", "GRA"),
            "eu-west-rbx" => ("Roubaix", "RBX"),
            "eu-west-sbg" => ("Strasbourg", "SBG"),
            "eu-west-lim" => ("Limburg", "LIM"),
            "eu-west-eri" => ("Erith", "ERI"),
            "eu-central-waw" => (
                if language == "fr" {
                    "Varsovie"
                } else {
                    "Warsaw"
                },
                "WAW",
            ),
            "eu-south-mil" => ("Milan", "MIL"),
            "ap-southeast-sgp" => (
                if language == "fr" {
                    "Singapour"
                } else {
                    "Singapore"
                },
                "SGP",
            ),
            "ap-southeast-syd" => ("Sydney", "SYD"),
            "ap-south-mum" => ("Mumbai", "YNM"),
            "us-east-vin" => ("Vint Hill", "VIN"),
            "us-west-hil" => ("Hillsboro", "HIL"),
            _ => return format!("{} ({})", self.center, self.key.code),
        };
        format!("{} [{}] ({})", city, abbreviation, self.region())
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
