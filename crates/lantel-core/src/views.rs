use std::collections::HashSet;

use serde::Serialize;

use crate::{
    config::Config,
    model::{freshness, now_epoch, Cache, Check, HostSnapshot, Peer},
};

#[derive(Debug, Clone, Serialize)]
pub struct LinkView {
    pub latency_ms: Option<f64>,
    pub loss_pct: Option<f64>,
    pub tunnel: Option<String>,
    pub nat: Option<String>,
    pub rx_bytes: Option<u64>,
    pub tx_bytes: Option<u64>,
    pub version: Option<String>,
    pub local: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentView {
    pub available: bool,
    pub cpu_percent: Option<f64>,
    pub mem_used_mib: Option<f64>,
    pub mem_total_mib: Option<f64>,
    pub temp_c: Option<f64>,
    pub net_rx_bps: Option<f64>,
    pub net_tx_bps: Option<f64>,
    pub uptime_secs: Option<u64>,
    pub cores: Option<u32>,
    pub os: Option<String>,
    pub disk_mount: Option<String>,
    pub disk_used_mib: Option<f64>,
    pub disk_total_mib: Option<f64>,
    pub updated_at: Option<i64>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceView {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub role: String,
    pub mesh_ip: Option<String>,
    pub online: bool,
    pub status: String,
    pub link: Option<LinkView>,
    pub agent: AgentView,
    pub checks: Vec<Check>,
    pub last_seen: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct DeviceCounts {
    pub online: u32,
    pub total: u32,
}

#[derive(Debug, Serialize)]
pub struct CheckSummary {
    pub up: u32,
    pub total: u32,
    pub failing: u32,
    pub avg_latency_ms: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Sources {
    pub easytier_ok: bool,
    pub easytier_updated_at: Option<i64>,
    pub checks_ok: bool,
    pub checks_updated_at: Option<i64>,
    pub checks_error: Option<String>,
    pub agents_ok: u32,
    pub agents_total: u32,
}

#[derive(Debug, Serialize)]
pub struct Overview {
    pub generated_at: i64,
    pub devices: DeviceCounts,
    pub checks: CheckSummary,
    pub availability_24h: Option<f64>,
    pub avg_latency_ms: Option<f64>,
    pub avg_mesh_latency_ms: Option<f64>,
    pub relay_latency_ms: Option<f64>,
    pub sources: Sources,
}

/// Native checks take precedence; Gatus is a compatibility fallback for
/// configurations that have not migrated yet.
pub fn checks(cache: &Cache) -> Vec<Check> {
    if !cache.native_checks.is_empty() {
        let mut checks: Vec<Check> = cache.native_checks.values().cloned().collect();
        checks.sort_by(|a, b| a.id.cmp(&b.id));
        checks
    } else {
        cache.gatus_checks.clone()
    }
}

pub fn overview(config: &Config, cache: &Cache) -> Overview {
    let devices = devices(config, cache);

    let total = devices.len() as u32;
    let online = devices.iter().filter(|device| device.online).count() as u32;

    let checks = checks(cache);
    let check_total = checks.len() as u32;
    let check_up = checks.iter().filter(|check| check.success).count() as u32;
    let check_failing = check_total.saturating_sub(check_up);

    let availability_24h = mean(
        checks
            .iter()
            .filter_map(|check| check.uptime_24h)
            .collect::<Vec<_>>(),
    );
    let avg_latency_ms = mean(
        checks
            .iter()
            .filter(|check| check.success)
            .filter_map(|check| check.latency_ms)
            .collect::<Vec<_>>(),
    );
    let avg_mesh_latency_ms = mean(
        devices
            .iter()
            .filter_map(|device| device.link.as_ref())
            .filter(|link| !link.local)
            .filter_map(|link| link.latency_ms)
            .collect::<Vec<_>>(),
    );
    let relay_latency_ms = cache
        .peers
        .iter()
        .filter(|peer| peer.is_relay)
        .filter_map(|peer| peer.latency_ms)
        .fold(None, |acc: Option<f64>, value| {
            Some(acc.map_or(value, |current| current.min(value)))
        });

    let native_checks = !config.checks.is_empty();
    let gatus = config.gatus_url.is_some();
    let (checks_ok, checks_updated_at, checks_error) = if native_checks {
        (
            cache.checks_error.is_none() && freshness(cache.checks_updated_at, 120),
            cache.checks_updated_at,
            cache.checks_error.clone(),
        )
    } else if gatus {
        (
            cache.gatus_error.is_none() && freshness(cache.gatus_updated_at, 30),
            cache.gatus_updated_at,
            cache.gatus_error.clone(),
        )
    } else {
        (true, None, None)
    };

    let agents_total = config
        .devices
        .iter()
        .filter(|device| device.agent_url.is_some() || device.netdata_url.is_some())
        .count() as u32;
    let agents_ok = config
        .devices
        .iter()
        .filter(|device| {
            cache
                .hosts
                .get(&device.id)
                .map(|snapshot| snapshot.available)
                .unwrap_or(false)
        })
        .count() as u32;

    Overview {
        generated_at: now_epoch(),
        devices: DeviceCounts { online, total },
        checks: CheckSummary {
            up: check_up,
            total: check_total,
            failing: check_failing,
            avg_latency_ms,
        },
        availability_24h,
        avg_latency_ms,
        avg_mesh_latency_ms,
        relay_latency_ms,
        sources: Sources {
            easytier_ok: freshness(cache.peers_updated_at, 15),
            easytier_updated_at: cache.peers_updated_at,
            checks_ok,
            checks_updated_at,
            checks_error,
            agents_ok,
            agents_total,
        },
    }
}

pub fn devices(config: &Config, cache: &Cache) -> Vec<DeviceView> {
    let mut devices = Vec::new();
    let mut used_ips: HashSet<String> = HashSet::new();
    let all_checks = checks(cache);

    for device in &config.devices {
        let peer = device
            .mesh_ip
            .as_ref()
            .and_then(|ip| {
                cache
                    .peers
                    .iter()
                    .find(|peer| peer.mesh_ip.as_deref() == Some(ip.as_str()))
            })
            .or_else(|| {
                cache
                    .peers
                    .iter()
                    .find(|peer| peer.hostname == device.id && !peer.is_relay)
            });

        if let Some(ip) = peer.and_then(|peer| peer.mesh_ip.clone()) {
            used_ips.insert(ip);
        }

        let snapshot = cache.hosts.get(&device.id).cloned().unwrap_or_default();
        let checks: Vec<Check> = all_checks
            .iter()
            .filter(|check| check.device_id.as_deref() == Some(device.id.as_str()))
            .cloned()
            .collect();

        let online = peer.is_some() || snapshot.available;
        let failed_checks = checks.iter().any(|check| !check.success);
        let loss_bad = peer
            .and_then(|peer| peer.loss_pct)
            .map(|loss| loss > 5.0)
            .unwrap_or(false);
        let status = if !online {
            "offline"
        } else if failed_checks || loss_bad {
            "degraded"
        } else {
            "online"
        };

        let last_seen = device
            .mesh_ip
            .as_ref()
            .and_then(|ip| cache.last_seen.get(ip).copied())
            .or_else(|| online.then(now_epoch));

        devices.push(DeviceView {
            id: device.id.clone(),
            name: device.name.clone(),
            kind: device.kind.clone().unwrap_or_else(|| "unknown".to_string()),
            role: device
                .role
                .clone()
                .unwrap_or_else(|| "Mesh 设备".to_string()),
            mesh_ip: device.mesh_ip.clone(),
            online,
            status: status.to_string(),
            link: peer.map(link_view),
            agent: agent_view(&snapshot),
            checks,
            last_seen,
        });
    }

    // Peers that joined the mesh without an inventory entry (future Mac/phone)
    // still show up as devices, with EasyTier link quality only.
    for peer in &cache.peers {
        if peer.is_relay || peer.is_local {
            continue;
        }
        let Some(ip) = peer.mesh_ip.clone() else {
            continue;
        };
        if used_ips.contains(&ip) {
            continue;
        }

        devices.push(DeviceView {
            id: peer.hostname.clone(),
            name: peer.hostname.clone(),
            kind: infer_kind(&peer.hostname),
            role: "Mesh 设备".to_string(),
            mesh_ip: Some(ip.clone()),
            online: true,
            status: "online".to_string(),
            link: Some(link_view(peer)),
            agent: agent_view(&HostSnapshot::default()),
            checks: Vec::new(),
            last_seen: cache.last_seen.get(&ip).copied(),
        });
    }

    devices
}

fn link_view(peer: &Peer) -> LinkView {
    LinkView {
        latency_ms: peer.latency_ms,
        loss_pct: peer.loss_pct,
        tunnel: peer.tunnel.clone(),
        nat: peer.nat.clone(),
        rx_bytes: peer.rx_bytes,
        tx_bytes: peer.tx_bytes,
        version: peer.version.clone(),
        local: peer.is_local,
    }
}

fn agent_view(snapshot: &HostSnapshot) -> AgentView {
    AgentView {
        available: snapshot.available,
        cpu_percent: snapshot.cpu_percent,
        mem_used_mib: snapshot.mem_used_mib,
        mem_total_mib: snapshot.mem_total_mib,
        temp_c: snapshot.temp_c,
        net_rx_bps: snapshot.net_rx_bps,
        net_tx_bps: snapshot.net_tx_bps,
        uptime_secs: snapshot.uptime_secs,
        cores: snapshot.cores,
        os: snapshot.os.clone(),
        disk_mount: snapshot.disk_mount.clone(),
        disk_used_mib: snapshot.disk_used_mib,
        disk_total_mib: snapshot.disk_total_mib,
        updated_at: snapshot.updated_at,
        error: snapshot.error.clone(),
    }
}

fn infer_kind(hostname: &str) -> String {
    let name = hostname.to_lowercase();
    if name.contains("phone") || name.contains("iphone") || name.contains("android") {
        "phone".to_string()
    } else if name.contains("mac") || name.contains("book") || name.contains("laptop") {
        "laptop".to_string()
    } else if name.contains("server") || name.contains("nas") || name.contains("samsung") {
        "server".to_string()
    } else {
        "unknown".to_string()
    }
}

fn mean(values: Vec<f64>) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    Some(values.iter().sum::<f64>() / values.len() as f64)
}
