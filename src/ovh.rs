use crate::model::{Availability, Key, Observation};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

pub fn endpoint(subsidiary: &str) -> &'static str {
    match subsidiary {
        "US" => "https://api.us.ovhcloud.com/v1",
        "ASIA" | "AU" | "CA" | "IN" | "QC" | "SG" | "WE" | "WS" => "https://ca.api.ovh.com/v1",
        _ => "https://eu.api.ovh.com/v1",
    }
}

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
    configurations: Vec<Configuration>,
}

#[derive(Deserialize)]
struct Configuration {
    name: String,
}

#[derive(Deserialize)]
struct Aggregated {
    models: Vec<Model>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Model {
    plan_code: String,
    datacenters: Vec<Datacenter>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Datacenter {
    code: String,
    datacenter: String,
    linux_status: String,
    windows_status: String,
    #[serde(default)]
    remote_storage: bool,
}

pub type Plans = BTreeMap<String, String>;

pub async fn catalog(client: &reqwest::Client, subsidiary: &str) -> Result<Plans, String> {
    let url = format!("{}/order/catalog/public/vps", endpoint(subsidiary));
    let body: Catalog = client
        .get(url)
        .query(&[("ovhSubsidiary", subsidiary)])
        .send()
        .await
        .map_err(|_| "catalog network failure")?
        .error_for_status()
        .map_err(|e| format!("catalog HTTP {:?}", e.status()))?
        .json()
        .await
        .map_err(|_| "invalid catalog response")?;
    let plans: Plans = body
        .plans
        .into_iter()
        .filter(|p| {
            p.plan_code == p.product && p.configurations.iter().any(|c| c.name == "vps_datacenter")
        })
        .map(|p| (p.plan_code, p.invoice_name))
        .collect();
    if plans.is_empty() {
        return Err("empty VPS catalog".into());
    }
    Ok(plans)
}

fn observations(
    response: Aggregated,
    subsidiary: &str,
    plans: &Plans,
) -> Result<Vec<Observation>, String> {
    if response.models.is_empty() {
        return Err("empty stock response".into());
    }
    let mut seen = BTreeMap::new();
    let mut conflicts = BTreeSet::new();
    for model in response.models {
        let Some(name) = plans.get(&model.plan_code) else {
            continue;
        };
        for dc in model.datacenters {
            if dc.code.is_empty() || dc.datacenter.is_empty() {
                return Err("empty datacenter identifier".into());
            }
            for (system, raw) in [("linux", &dc.linux_status), ("windows", &dc.windows_status)] {
                let Some(status) = Availability::parse(raw) else {
                    continue;
                };
                let key = Key {
                    subsidiary: subsidiary.into(),
                    plan: model.plan_code.clone(),
                    code: dc.code.clone(),
                    system: system.into(),
                    remote_storage: dc.remote_storage,
                    variant: String::new(),
                };
                let obs = Observation {
                    key: key.clone(),
                    name: name.clone(),
                    center: dc.datacenter.clone(),
                    status,
                };
                if seen
                    .get(&key)
                    .is_some_and(|previous: &Observation| previous.status != status)
                {
                    conflicts.insert(key.clone());
                }
                seen.insert(key, obs);
            }
        }
    }
    for key in conflicts {
        seen.remove(&key);
    }
    if seen.is_empty() {
        return Err("no recognized stock observations".into());
    }
    Ok(seen.into_values().collect())
}

pub async fn stock(
    client: &reqwest::Client,
    subsidiary: &str,
    plans: &Plans,
) -> Result<Vec<Observation>, String> {
    let url = format!(
        "{}/vps/order/rule/datacenter/aggregated",
        endpoint(subsidiary)
    );
    let mut result = Vec::new();
    let codes: Vec<_> = plans.keys().collect();
    for chunk in codes.chunks(50) {
        let csv = chunk
            .iter()
            .map(|x| x.as_str())
            .collect::<Vec<_>>()
            .join(",");
        let response = client
            .get(&url)
            .query(&[("ovhSubsidiary", subsidiary), ("planCodes", &csv)])
            .send()
            .await
            .map_err(|_| "stock network failure")?;
        if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            let wait = response
                .headers()
                .get("retry-after")
                .and_then(|h| h.to_str().ok())
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(60)
                .clamp(1, 3600);
            tokio::time::sleep(Duration::from_secs(wait)).await;
            return Err("OVH rate limit".into());
        }
        let body = response
            .error_for_status()
            .map_err(|e| format!("stock HTTP {:?}", e.status()))?
            .json()
            .await
            .map_err(|_| "invalid stock response")?;
        result.extend(observations(body, subsidiary, plans)?);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflicts_and_unknown_status_are_ignored() {
        let plans = Plans::from([("p".into(), "Plan".into())]);
        let response: Aggregated = serde_json::from_str(r#"{"models":[{"planCode":"p","datacenters":[{"code":"eu-x","datacenter":"X","linuxStatus":"available","windowsStatus":"future"},{"code":"eu-x","datacenter":"X","linuxStatus":"out-of-stock","windowsStatus":"future"},{"code":"eu-x","datacenter":"X","linuxStatus":"available","windowsStatus":"out-of-stock","remoteStorage":true}]}]}"#).unwrap();
        let rows = observations(response, "FR", &plans).unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|r| r.key.remote_storage));
    }
}
