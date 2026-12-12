use std::{sync::Arc, time::Duration};

use serde::Deserialize;
use tokio::process::Command;

use crate::model::{now_epoch, AppState, Peer, Sample};

#[derive(Debug, Deserialize)]
struct RawPeer {
    #[serde(default)]
    cidr: String,
    #[serde(default)]
    ipv4: String,
    #[serde(default)]
    hostname: String,
    #[serde(default)]
    cost: String,
    #[serde(default)]
    lat_ms: String,
    #[serde(default)]
    loss_rate: String,
    #[serde(default)]
    rx_bytes: String,
    #[serde(default)]
    tx_bytes: String,
    #[serde(default)]
    tunnel_proto: String,
    #[serde(default)]
    nat_type: String,
    #[serde(default)]
    version: String,
}

pub fn spawn(state: Arc<AppState>) {
    tokio::spawn(async move {
        let interval = Duration::from_secs(state.config.mesh_poll_seconds.max(2));
        loop {
            if let Err(error) = poll(&state).await {
                tracing::warn!("easytier poll failed: {error:#}");
            }
            tokio::time::sleep(interval).await;
        }
    });
}

async fn poll(state: &AppState) -> anyhow::Result<()> {
    let cli = state
        .config
        .easytier_cli
        .as_deref()
        .unwrap_or("easytier-cli");

    let output = Command::new(cli)
        .args(["-o", "json", "peer"])
        .kill_on_drop(true)
        .output()
        .await?;
    if !output.status.success() {
        anyhow::bail!(
            "easytier-cli exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }

    let raw: Vec<RawPeer> = serde_json::from_slice(&output.stdout)?;
    let now = now_epoch();

    let mut cache = state.cache.write().await;
    let mut peers = Vec::with_capacity(raw.len());
    for peer in raw {
        let is_local = peer.cost.eq_ignore_ascii_case("local");
        let is_relay = peer.cidr.is_empty();
        let mesh_ip = (!peer.ipv4.is_empty()).then_some(peer.ipv4);

        let latency_ms = parse_number(&peer.lat_ms);
        let loss_pct = parse_percent(&peer.loss_rate);

        if !is_local {
            let history_key = if is_relay {
                Some("relay".to_string())
            } else {
                mesh_ip.clone()
            };
            if let (Some(key), Some(latency)) = (history_key, latency_ms) {
                let history = cache.latency_history.entry(key).or_default();
                history.push(Sample {
                    t: now as f64,
                    v: latency,
                });
                // 1 hour of samples at the default 5s interval.
                let max = 720;
                if history.len() > max {
                    history.drain(0..history.len() - max);
                }
                if !is_relay {
                    if let Some(ip) = mesh_ip.clone() {
                        cache.last_seen.insert(ip, now);
                    }
                }
            }
        }

        peers.push(Peer {
            hostname: peer.hostname,
            mesh_ip,
            is_local,
            is_relay,
            latency_ms,
            loss_pct,
            rx_bytes: parse_bytes(&peer.rx_bytes),
            tx_bytes: parse_bytes(&peer.tx_bytes),
            tunnel: non_dash(&peer.tunnel_proto),
            nat: non_dash(&peer.nat_type),
            version: non_dash(&peer.version),
        });
    }

    cache.peers = peers;
    cache.peers_updated_at = Some(now);
    Ok(())
}

fn parse_number(value: &str) -> Option<f64> {
    let value = value.trim();
    if value.is_empty() || value == "-" {
        return None;
    }
    value.trim_end_matches('%').parse().ok()
}

fn parse_percent(value: &str) -> Option<f64> {
    parse_number(value)
}

fn non_dash(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() || value == "-" {
        None
    } else {
        Some(value.to_string())
    }
}

fn parse_bytes(value: &str) -> Option<u64> {
    let value = value.trim();
    if value.is_empty() || value == "-" {
        return None;
    }
    let mut parts = value.split_whitespace();
    let number: f64 = parts.next()?.parse().ok()?;
    let unit = parts.next().unwrap_or("B").to_ascii_lowercase();
    let multiplier = match unit.as_str() {
        "b" => 1.0,
        "kb" => 1024.0,
        "mb" => 1024.0 * 1024.0,
        "gb" => 1024.0 * 1024.0 * 1024.0,
        "tb" => 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => 1.0,
    };
    Some((number * multiplier) as u64)
}
