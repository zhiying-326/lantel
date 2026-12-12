use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use serde_json::Value;

use crate::model::{now_epoch, AppState, HostSnapshot};

#[derive(Default, Clone)]
struct HostMeta {
    info_at: Option<Instant>,
    cores: Option<u32>,
    ram_total_mib: Option<f64>,
    os: Option<String>,
    temp_chart: Option<String>,
    temp_checked_at: Option<Instant>,
}

pub fn spawn(state: Arc<AppState>) {
    tokio::spawn(async move {
        let mut metas: HashMap<String, HostMeta> = HashMap::new();
        loop {
            for device in state.config.devices.clone() {
                // The Lantel agent is the preferred source; Netdata is only a
                // legacy fallback for devices that do not expose an agent.
                if device.agent_url.is_some() {
                    continue;
                }
                let Some(base) = device.netdata_url.clone() else {
                    continue;
                };
                let meta = metas.entry(device.id.clone()).or_default();
                let snapshot = collect_host(&state, &base, meta).await;
                let mut cache = state.cache.write().await;
                cache.hosts.insert(device.id.clone(), snapshot);
            }
            let interval = Duration::from_secs(state.config.poll_seconds.max(5));
            tokio::time::sleep(interval).await;
        }
    });
}

/// Query the Netdata v1 data API. Rows are returned newest-first by Netdata.
pub async fn data(
    state: &AppState,
    base: &str,
    chart: &str,
    after_secs: i64,
    points: u32,
) -> anyhow::Result<(Vec<String>, Vec<Vec<f64>>)> {
    let url = format!(
        "{}/api/v1/data?chart={}&after=-{}&points={}&format=json",
        base.trim_end_matches('/'),
        chart,
        after_secs,
        points
    );
    let value: Value = state
        .http
        .get(&url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let labels = value["labels"]
        .as_array()
        .map(|labels| {
            labels
                .iter()
                .filter_map(|label| label.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    let mut rows = Vec::new();
    if let Some(data) = value["data"].as_array() {
        for row in data {
            let Some(values) = row.as_array() else {
                continue;
            };
            rows.push(
                values
                    .iter()
                    .map(|value| value.as_f64().unwrap_or(f64::NAN))
                    .collect(),
            );
        }
    }
    Ok((labels, rows))
}

async fn fetch_info(
    state: &AppState,
    base: &str,
) -> anyhow::Result<(Option<u32>, Option<f64>, Option<String>)> {
    let value: Value = state
        .http
        .get(format!("{}/api/v1/info", base.trim_end_matches('/')))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let cores = value["cores_total"]
        .as_str()
        .and_then(|value| value.parse().ok());
    let ram_total_mib = value["ram_total"]
        .as_str()
        .and_then(|value| value.parse::<f64>().ok())
        .map(|bytes| bytes / (1024.0 * 1024.0));
    let os = match (value["os_name"].as_str(), value["os_version"].as_str()) {
        (Some(name), Some(version)) => Some(format!("{name} {version}")),
        (Some(name), None) => Some(name.to_string()),
        _ => None,
    };
    Ok((cores, ram_total_mib, os))
}

async fn discover_temp_chart(state: &AppState, base: &str) -> Option<String> {
    let value: Value = state
        .http
        .get(format!("{}/api/v1/charts", base.trim_end_matches('/')))
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;

    let charts = value["charts"].as_object()?;
    let mut candidates: Vec<&str> = charts
        .keys()
        .filter(|id| id.starts_with("sensors.temperature_") && id.ends_with("_input"))
        .map(String::as_str)
        .collect();

    candidates.sort_by_key(|id| {
        let priority = if id.contains("coretemp") {
            0
        } else if id.contains("k10temp") {
            1
        } else if id.contains("cpu") || id.contains("thermal") {
            2
        } else {
            3
        };
        (priority, id.len())
    });

    candidates.first().map(|id| id.to_string())
}

async fn collect_host(state: &AppState, base: &str, meta: &mut HostMeta) -> HostSnapshot {
    let mut snapshot = HostSnapshot::default();
    let mut errors: Vec<String> = Vec::new();

    let info_stale = meta
        .info_at
        .map(|at| at.elapsed().as_secs() > 60)
        .unwrap_or(true);
    if info_stale {
        match fetch_info(state, base).await {
            Ok((cores, ram_total_mib, os)) => {
                meta.cores = cores;
                meta.ram_total_mib = ram_total_mib;
                meta.os = os;
                meta.info_at = Some(Instant::now());
            }
            Err(error) => errors.push(format!("info: {error}")),
        }
    }
    snapshot.cores = meta.cores;
    snapshot.mem_total_mib = meta.ram_total_mib;
    snapshot.os = meta.os.clone();

    match data(state, base, "system.cpu", 60, 1).await {
        Ok((_labels, rows)) => {
            if let Some(row) = rows.first() {
                let total: f64 = row
                    .iter()
                    .skip(1)
                    .filter(|value| value.is_finite())
                    .copied()
                    .sum();
                snapshot.cpu_percent = Some(total.clamp(0.0, 100.0));
            }
        }
        Err(error) => errors.push(format!("cpu: {error}")),
    }

    match data(state, base, "system.ram", 60, 1).await {
        Ok((labels, rows)) => {
            if let Some(row) = rows.first() {
                if let Some(index) = labels.iter().position(|label| label == "used") {
                    snapshot.mem_used_mib =
                        row.get(index).copied().filter(|value| value.is_finite());
                }
            }
        }
        Err(error) => errors.push(format!("ram: {error}")),
    }

    let mut network = data(state, base, "net.easytier0", 60, 1).await;
    if network.is_err() {
        network = data(state, base, "system.net", 60, 1).await;
    }
    match network {
        Ok((labels, rows)) => {
            if let Some(row) = rows.first() {
                if let Some(index) = labels.iter().position(|label| label == "received") {
                    snapshot.net_rx_bps = row
                        .get(index)
                        .copied()
                        .filter(|value| value.is_finite())
                        // Netdata reports kilobits/s; convert to bytes/s.
                        .map(|value| value.max(0.0) * 125.0);
                }
                if let Some(index) = labels.iter().position(|label| label == "sent") {
                    snapshot.net_tx_bps = row
                        .get(index)
                        .copied()
                        .filter(|value| value.is_finite())
                        .map(|value| (-value).max(0.0) * 125.0);
                }
            }
        }
        Err(error) => errors.push(format!("net: {error}")),
    }

    match data(state, base, "system.uptime", 60, 1).await {
        Ok((_labels, rows)) => {
            if let Some(row) = rows.first() {
                snapshot.uptime_secs = row
                    .get(1)
                    .copied()
                    .filter(|value| value.is_finite())
                    .map(|value| value.max(0.0) as u64);
            }
        }
        Err(error) => errors.push(format!("uptime: {error}")),
    }

    let temp_stale = meta.temp_chart.is_none()
        && meta
            .temp_checked_at
            .map(|at| at.elapsed().as_secs() > 300)
            .unwrap_or(true);
    if temp_stale {
        meta.temp_chart = discover_temp_chart(state, base).await;
        meta.temp_checked_at = Some(Instant::now());
    }
    if let Some(chart) = &meta.temp_chart {
        match data(state, base, chart, 60, 1).await {
            Ok((_labels, rows)) => {
                if let Some(row) = rows.first() {
                    snapshot.temp_c = row.get(1).copied().filter(|value| value.is_finite());
                }
            }
            Err(error) => errors.push(format!("temp: {error}")),
        }
    }
    snapshot.temp_chart = meta.temp_chart.clone();

    snapshot.available = snapshot.cpu_percent.is_some()
        || snapshot.mem_used_mib.is_some()
        || snapshot.temp_c.is_some();
    snapshot.updated_at = Some(now_epoch());
    if !errors.is_empty() {
        snapshot.error = Some(errors.join("; "));
    }
    snapshot
}
