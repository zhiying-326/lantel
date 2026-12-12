use std::{sync::Arc, time::Duration};

use serde::Deserialize;

use crate::model::{now_epoch, AppState, HostSnapshot};

#[derive(Debug, Deserialize)]
struct AgentSnapshot {
    #[serde(default)]
    uptime_secs: u64,
    #[serde(default)]
    cpu_percent: f64,
    #[serde(default)]
    cores: usize,
    #[serde(default)]
    memory_used_bytes: u64,
    #[serde(default)]
    memory_total_bytes: u64,
    #[serde(default)]
    temperature_c: Option<f64>,
    #[serde(default)]
    disks: Vec<DiskUsage>,
    #[serde(default)]
    net_rx_bps: f64,
    #[serde(default)]
    net_tx_bps: f64,
    #[serde(default)]
    os: String,
}

#[derive(Debug, Deserialize)]
struct DiskUsage {
    mount: String,
    used_bytes: u64,
    total_bytes: u64,
}

pub fn spawn(state: Arc<AppState>) {
    tokio::spawn(async move {
        let interval = Duration::from_secs(state.config.poll_seconds.max(5));
        loop {
            for device in state.config.devices.clone() {
                let Some(base) = device.agent_url.clone() else {
                    continue;
                };
                let snapshot = collect(&state, &device.id, &base).await;
                state
                    .cache
                    .write()
                    .await
                    .hosts
                    .insert(device.id.clone(), snapshot);
            }
            tokio::time::sleep(interval).await;
        }
    });
}

async fn collect(state: &AppState, device_id: &str, base: &str) -> HostSnapshot {
    let url = format!("{}/v1/snapshot", base.trim_end_matches('/'));
    let result = state.http.get(&url).send().await;

    let response = match result {
        Ok(response) => match response.error_for_status() {
            Ok(response) => response,
            Err(error) => {
                return HostSnapshot {
                    error: Some(format!("agent HTTP error: {error}")),
                    updated_at: Some(now_epoch()),
                    ..HostSnapshot::default()
                };
            }
        },
        Err(error) => {
            return HostSnapshot {
                error: Some(format!("agent unreachable: {error}")),
                updated_at: Some(now_epoch()),
                ..HostSnapshot::default()
            };
        }
    };

    let snapshot: AgentSnapshot = match response.json().await {
        Ok(snapshot) => snapshot,
        Err(error) => {
            return HostSnapshot {
                error: Some(format!("invalid agent response: {error}")),
                updated_at: Some(now_epoch()),
                ..HostSnapshot::default()
            };
        }
    };

    let ts = now_epoch();
    let mem_used_mib = snapshot.memory_used_bytes as f64 / 1_048_576.0;
    let mem_total_mib = snapshot.memory_total_bytes as f64 / 1_048_576.0;

    let root_disk = snapshot
        .disks
        .iter()
        .find(|disk| disk.mount == "/")
        .or_else(|| snapshot.disks.iter().find(|disk| disk.total_bytes > 0));
    let disk_used_mib = root_disk.map(|disk| disk.used_bytes as f64 / 1_048_576.0);
    let disk_total_mib = root_disk.map(|disk| disk.total_bytes as f64 / 1_048_576.0);
    let disk_mount = root_disk.map(|disk| disk.mount.clone());

    let mut samples: Vec<(&str, f64)> = vec![
        ("cpu", snapshot.cpu_percent),
        ("mem_used", mem_used_mib),
        ("mem_total", mem_total_mib),
        ("net_rx", snapshot.net_rx_bps),
        ("net_tx", snapshot.net_tx_bps),
        ("uptime", snapshot.uptime_secs as f64),
    ];
    if let Some(temp) = snapshot.temperature_c {
        samples.push(("temp", temp));
    }
    if let (Some(used), Some(total)) = (disk_used_mib, disk_total_mib) {
        samples.push(("disk_used", used));
        samples.push(("disk_total", total));
    }

    if let Err(error) = state.store.insert_samples(device_id, ts, &samples) {
        tracing::warn!("failed to store agent samples for {device_id}: {error:#}");
    }

    HostSnapshot {
        available: true,
        cpu_percent: Some(snapshot.cpu_percent),
        mem_used_mib: Some(mem_used_mib),
        mem_total_mib: Some(mem_total_mib),
        temp_c: snapshot.temperature_c,
        net_rx_bps: Some(snapshot.net_rx_bps),
        net_tx_bps: Some(snapshot.net_tx_bps),
        uptime_secs: Some(snapshot.uptime_secs),
        cores: Some(snapshot.cores as u32),
        os: Some(snapshot.os.clone()),
        disk_mount,
        disk_used_mib,
        disk_total_mib,
        updated_at: Some(ts),
        error: None,
        ..HostSnapshot::default()
    }
}
