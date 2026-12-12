use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use serde::Deserialize;

use crate::model::{now_epoch, AppState, Check};

#[derive(Debug, Deserialize)]
struct RawEndpoint {
    name: String,
    #[serde(default)]
    group: String,
    key: String,
    #[serde(default)]
    results: Vec<RawResult>,
}

#[derive(Debug, Deserialize)]
struct RawResult {
    #[serde(default)]
    hostname: Option<String>,
    #[serde(default)]
    duration: Option<u64>,
    #[serde(default)]
    success: bool,
    #[serde(default)]
    timestamp: Option<String>,
    #[serde(rename = "conditionResults", default)]
    condition_results: Vec<RawCondition>,
}

#[derive(Debug, Deserialize)]
struct RawCondition {
    #[serde(default)]
    condition: String,
    #[serde(default)]
    success: bool,
}

pub fn spawn(state: Arc<AppState>) {
    tokio::spawn(async move {
        let mut uptime_cache: HashMap<String, (Instant, f64)> = HashMap::new();
        loop {
            if state.config.gatus_url.is_some() {
                match poll(&state, &mut uptime_cache).await {
                    Ok(()) => {}
                    Err(error) => {
                        tracing::warn!("gatus poll failed: {error:#}");
                        let mut cache = state.cache.write().await;
                        cache.gatus_error = Some(format!("{error:#}"));
                    }
                }
            }
            let interval = Duration::from_secs(state.config.poll_seconds.max(5));
            tokio::time::sleep(interval).await;
        }
    });
}

async fn poll(
    state: &AppState,
    uptime_cache: &mut HashMap<String, (Instant, f64)>,
) -> anyhow::Result<()> {
    let base = state
        .config
        .gatus_url
        .as_deref()
        .expect("gatus_url checked by caller")
        .trim_end_matches('/');

    let endpoints: Vec<RawEndpoint> = state
        .http
        .get(format!("{base}/api/v1/endpoints/statuses"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let mut checks = Vec::with_capacity(endpoints.len());
    for endpoint in endpoints {
        let latest = endpoint.results.last();
        let latency_ms = latest
            .and_then(|result| result.duration)
            .map(|nanos| nanos as f64 / 1_000_000.0);
        let success = latest.map(|result| result.success).unwrap_or(false);
        let target = latest.and_then(|result| result.hostname.clone());
        let last_check = latest.and_then(|result| result.timestamp.clone());
        let condition_failures = latest
            .map(|result| {
                result
                    .condition_results
                    .iter()
                    .filter(|condition| !condition.success)
                    .map(|condition| condition.condition.clone())
                    .collect()
            })
            .unwrap_or_default();

        let uptime_24h = uptime_for(state, base, &endpoint.key, uptime_cache).await;
        let device_id = state
            .config
            .devices
            .iter()
            .filter(|device| endpoint.name.starts_with(&format!("{}-", device.id)))
            .max_by_key(|device| device.id.len())
            .map(|device| device.id.clone());

        checks.push(Check {
            id: endpoint.name.clone(),
            key: endpoint.key,
            label: label_for(&endpoint.name),
            device_id,
            group: endpoint.group,
            success,
            latency_ms,
            uptime_24h,
            target,
            last_check,
            condition_failures,
        });
    }

    let mut cache = state.cache.write().await;
    cache.gatus_checks = checks;
    cache.gatus_updated_at = Some(now_epoch());
    cache.gatus_error = None;
    Ok(())
}

async fn uptime_for(
    state: &AppState,
    base: &str,
    key: &str,
    cache: &mut HashMap<String, (Instant, f64)>,
) -> Option<f64> {
    if let Some((fetched_at, value)) = cache.get(key) {
        if fetched_at.elapsed().as_secs() < 60 {
            return Some(*value);
        }
    }

    let response = state
        .http
        .get(format!("{base}/api/v1/endpoints/{key}/uptimes/24h"))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?;
    let value: f64 = response.text().await.ok()?.trim().parse().ok()?;
    cache.insert(key.to_string(), (Instant::now(), value));
    Some(value)
}

fn label_for(name: &str) -> String {
    if name == "internet" {
        return "公网连通".to_string();
    }
    let suffix = name.rsplit('-').next().unwrap_or(name);
    match suffix {
        "ping" => "连通性",
        "ssh" => "SSH",
        "easytier" => "EasyTier",
        "netdata" => "Netdata",
        other => other,
    }
    .to_string()
}
