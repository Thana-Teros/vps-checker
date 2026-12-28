use crate::config::{Filters, matches};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct Key {
    pub subsidiary: String,
    pub plan: String,
    pub code: String,
    pub system: String,
    pub remote_storage: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub variant: String,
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
    pub fn is_kimsufi(&self) -> bool {
        self.key.plan.starts_with("kimsufi:")
    }
    pub fn is_dedicated(&self) -> bool {
        self.key.plan.contains(':')
    }

    pub fn family(&self) -> &str {
        match self.key.plan.split_once(':').map(|(family, _)| family) {
            Some("kimsufi") => "Kimsufi",
            Some("sys") => "So you Start",
            Some("rise") => "Rise",
            Some("advance") => "Advance",
            Some("game") => "Game",
            Some("scale") => "Scale",
            Some("high-grade") => "High Grade",
            Some(_) => "Bare Metal",
            None => "VPS",
        }
    }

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
            && (self.is_dedicated() || matches(&filters.systems, &self.key.system))
            && matches(&filters.subsidiaries, &self.key.subsidiary)
    }

    pub fn offer_url(&self) -> String {
        if let Some(plan) = self.key.plan.strip_prefix("kimsufi:") {
            let mut url = reqwest::Url::parse(if self.key.subsidiary == "FR" {
                "https://eco.ovhcloud.com/fr/kimsufi/"
            } else {
                "https://eco.ovhcloud.com/en/kimsufi/"
            })
            .expect("static URL");
            url.query_pairs_mut().append_pair("planCode", plan);
            return url.into();
        }
        if let Some((family, plan)) = self.key.plan.split_once(':') {
            let lang = if self.key.subsidiary == "FR" {
                "fr"
            } else {
                "en"
            };
            let base = if family == "sys" || family == "rise" {
                let page = if family == "sys" {
                    "so-you-start"
                } else {
                    "rise"
                };
                format!("https://eco.ovhcloud.com/{lang}/{page}/")
            } else {
                format!("https://www.ovhcloud.com/{lang}/bare-metal/prices/")
            };
            let mut url = reqwest::Url::parse(&base).expect("static URL");
            url.query_pairs_mut().append_pair("planCode", plan);
            return url.into();
        }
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
                variant: String::new(),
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
