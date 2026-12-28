//! Independent Rust integration of OVHcloud's public eco catalog and dedicated stock API.
use crate::{
    model::{Availability, Key, Observation},
    ovh::{Plans, endpoint},
};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct Catalog {
    plans: Vec<Plan>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Plan {
    plan_code: String,
    invoice_name: String,
    product: String,
}

fn plans(body: Catalog) -> Plans {
    body.plans
        .into_iter()
        .filter(|p| {
            // The current public catalog identifies KS products with the sk product code.
            p.product.contains("sk") && p.invoice_name.starts_with("KS-")
        })
        .map(|p| (format!("kimsufi:{}", p.plan_code), p.invoice_name))
        .collect()
}

pub async fn catalog(client: &reqwest::Client, subsidiary: &str) -> Result<Plans, String> {
    let body = client
        .get(format!("{}/order/catalog/public/eco", endpoint(subsidiary)))
        .query(&[("ovhSubsidiary", subsidiary)])
        .send()
        .await
        .map_err(|_| "Kimsufi catalog network failure")?
        .error_for_status()
        .map_err(|e| format!("Kimsufi catalog HTTP {:?}", e.status()))?
        .json::<Catalog>()
        .await
        .map_err(|_| "invalid Kimsufi catalog")?;
    let selected = plans(body);
    if selected.is_empty() {
        return Err("no Kimsufi models in catalog".into());
    }
    Ok(selected)
}

fn range(plan: &Plan) -> &'static str {
    let name = plan.invoice_name.to_ascii_lowercase();
    match name.split('-').next().unwrap_or_default() {
        "ks" => "kimsufi",
        "sys" => "sys",
        "rise" => "rise",
        "advance" => "advance",
        "game" => "game",
        "scale" => "scale",
        "hgr" => "high-grade",
        _ => "other-dedicated",
    }
}

pub async fn dedicated_catalog(
    client: &reqwest::Client,
    subsidiary: &str,
    catalog: &str,
    config: &crate::config::Config,
) -> Result<Plans, String> {
    let mut result = Plans::new();
    let body = client
        .get(format!(
            "{}/order/catalog/public/{catalog}",
            endpoint(subsidiary)
        ))
        .query(&[("ovhSubsidiary", subsidiary)])
        .send()
        .await
        .map_err(|_| format!("{catalog}: network failure"))?
        .error_for_status()
        .map_err(|_| format!("{catalog}: HTTP failure"))?
        .json::<Catalog>()
        .await
        .map_err(|_| format!("{catalog}: invalid catalog"))?;
    for plan in body.plans {
        let family = range(&plan);
        let key = format!("{family}:{}", plan.plan_code);
        if family != "kimsufi" && config.enabled_plan(&key) {
            result.insert(key, plan.invoice_name);
        }
    }
    Ok(result)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Stock {
    plan_code: String,
    fqn: String,
    datacenters: Vec<Datacenter>,
}
#[derive(Deserialize)]
struct Datacenter {
    datacenter: String,
    availability: String,
}

fn status(raw: &str) -> Option<Availability> {
    match raw {
        "unavailable" => Some(Availability::Unavailable),
        "1H-high" | "1H-low" => Some(Availability::Available),
        value
            if value
                .strip_suffix('H')
                .is_some_and(|n| n.parse::<u32>().is_ok()) =>
        {
            Some(Availability::Available)
        }
        _ => None,
    }
}

fn observations(
    rows: Vec<Stock>,
    subsidiary: &str,
    plans: &Plans,
) -> Result<Vec<Observation>, String> {
    let mut result = BTreeMap::new();
    let mut conflicts = BTreeSet::new();
    let by_code: BTreeMap<_, _> = plans
        .iter()
        .filter_map(|(plan, name)| plan.split_once(':').map(|(_, code)| (code, (plan, name))))
        .collect();
    for row in rows {
        let Some(&(plan, name)) = by_code.get(row.plan_code.as_str()) else {
            continue;
        };
        if row.fqn.is_empty() {
            continue;
        }
        for dc in row.datacenters {
            let Some(status) = status(&dc.availability) else {
                continue;
            };
            if dc.datacenter.is_empty() {
                continue;
            }
            let code = match dc.datacenter.as_str() {
                "bhs" => "ca-east-bhs",
                "gra" => "eu-west-gra",
                "rbx" => "eu-west-rbx",
                "sbg" => "eu-west-sbg",
                "fra" => "eu-west-lim",
                "lon" => "eu-west-eri",
                "waw" => "eu-central-waw",
                "sgp" => "ap-southeast-sgp",
                "syd" => "ap-southeast-syd",
                "mum" => "ap-south-mum",
                "vin" => "us-east-vin",
                "hil" => "us-west-hil",
                other => other,
            };
            let key = Key {
                subsidiary: subsidiary.into(),
                plan: plan.clone(),
                code: code.into(),
                system: "baremetal".into(),
                remote_storage: false,
                variant: row.fqn.clone(),
            };
            let obs = Observation {
                key: key.clone(),
                name: name.clone(),
                center: dc.datacenter.to_uppercase(),
                status,
            };
            if result
                .get(&key)
                .is_some_and(|old: &Observation| old.status != status)
            {
                conflicts.insert(key.clone());
            }
            result.insert(key, obs);
        }
    }
    result.retain(|key, _| !conflicts.contains(key));
    if result.is_empty() {
        return Err("no recognized Kimsufi stock observations".into());
    }
    Ok(result.into_values().collect())
}

pub async fn stock(
    client: &reqwest::Client,
    subsidiary: &str,
    plans: &Plans,
) -> Result<Vec<Observation>, String> {
    let rows = client
        .get(format!(
            "{}/dedicated/server/datacenter/availabilities",
            endpoint(subsidiary)
        ))
        .send()
        .await
        .map_err(|_| "Dedicated stock network failure")?
        .error_for_status()
        .map_err(|e| format!("Dedicated stock HTTP {:?}", e.status()))?
        .json::<Vec<Stock>>()
        .await
        .map_err(|_| "invalid dedicated stock")?;
    observations(rows, subsidiary, plans)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dedicated_ranges_follow_commercial_names() {
        for (name, expected) in [
            ("SYS-1", "sys"),
            ("RISE-GAME-1", "rise"),
            ("ADVANCE-STOR", "advance"),
            ("GAME-1", "game"),
            ("SCALE-a1", "scale"),
            ("HGR-SAP-1", "high-grade"),
            ("HGR-HCI-a1", "high-grade"),
            ("NEW-1", "other-dedicated"),
            ("KS-1", "kimsufi"),
        ] {
            let plan = Plan {
                plan_code: "p".into(),
                invoice_name: name.into(),
                product: "p".into(),
            };
            assert_eq!(range(&plan), expected);
        }
    }

    #[test]
    fn only_known_delivery_values_are_available() {
        assert_eq!(status("unavailable"), Some(Availability::Unavailable));
        assert_eq!(status("72H"), Some(Availability::Available));
        assert_eq!(status("1H"), Some(Availability::Available));
        assert_eq!(status("1H-low"), Some(Availability::Available));
        assert_eq!(status("1H-high"), Some(Availability::Available));
        assert_eq!(status("unknown"), None);
        assert_eq!(status("comingSoon"), None);
        assert_eq!(status("future"), None);
    }
    #[test]
    fn hardware_variants_are_distinct() {
        let plans = Plans::from([("kimsufi:p".into(), "KS-1".into())]);
        let rows: Vec<Stock> = serde_json::from_str(r#"[{"planCode":"p","fqn":"ram-a.disk-a","datacenters":[{"datacenter":"gra","availability":"1H"}]},{"planCode":"p","fqn":"ram-b.disk-b","datacenters":[{"datacenter":"gra","availability":"unavailable"}]}]"#).unwrap();
        let obs = observations(rows, "FR", &plans).unwrap();
        assert_eq!(obs.len(), 2);
        assert_ne!(obs[0].key, obs[1].key);
        assert!(
            obs.iter()
                .all(|o| o.selected(&crate::config::Filters::default()))
        );
    }

    #[test]
    fn conflicting_and_unknown_stock_does_not_become_unavailable() {
        let plans = Plans::from([("kimsufi:p".into(), "KS-1".into())]);
        let rows = serde_json::from_str(r#"[{"planCode":"p","fqn":"variant","datacenters":[{"datacenter":"gra","availability":"1H-low"},{"datacenter":"gra","availability":"unavailable"},{"datacenter":"bhs","availability":"comingSoon"}]}]"#).unwrap();
        assert!(observations(rows, "FR", &plans).is_err());
    }

    #[test]
    fn old_vps_state_keys_remain_readable() {
        let key: Key = serde_json::from_str(r#"{"subsidiary":"FR","plan":"vps-2027-model2","code":"eu-west-gra","system":"linux","remote_storage":false}"#).unwrap();
        assert!(key.variant.is_empty());
        assert!(serde_json::to_value(key).unwrap().get("variant").is_none());
    }

    #[tokio::test]
    #[ignore = "read-only live OVHcloud API check"]
    async fn live_catalog_and_stock() {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .unwrap();
        let plans = catalog(&client, "FR").await.unwrap();
        let rows = stock(&client, "FR", &plans).await.unwrap();
        assert!(!plans.is_empty());
        assert!(
            rows.iter()
                .all(|o| o.is_kimsufi() && plans.contains_key(&o.key.plan))
        );
        println!(
            "Kimsufi FR: {} catalog plans, {} stock observations",
            plans.len(),
            rows.len()
        );
    }
}
