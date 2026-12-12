use std::{collections::BTreeMap, sync::Arc};

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use serde::{Deserialize, Serialize};

use crate::{
    collectors::netdata::data,
    model::{now_epoch, AppState, Check},
    views::{self, DeviceView},
};

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/overview", get(overview))
        .route("/api/devices", get(devices))
        .route("/api/devices/{id}", get(device_detail))
        .route("/api/checks", get(checks))
        .route("/api/mesh/traffic", get(mesh_traffic))
        .route("/api/mesh/latency", get(mesh_latency))
        .with_state(state)
        .fallback(crate::web::static_handler)
}

async fn health(State(state): State<Arc<AppState>>) -> Json<serde_json::Value> {
    let cache = state.cache.read().await;
    Json(serde_json::json!({
        "ok": true,
        "version": env!("CARGO_PKG_VERSION"),
        "uptime_secs": cache.started_at.elapsed().as_secs(),
    }))
}

async fn overview(State(state): State<Arc<AppState>>) -> Json<views::Overview> {
    let cache = state.cache.read().await;
    Json(views::overview(&state.config, &cache))
}

async fn devices(State(state): State<Arc<AppState>>) -> Json<Vec<DeviceView>> {
    let cache = state.cache.read().await;
    Json(views::devices(&state.config, &cache))
}

async fn checks(State(state): State<Arc<AppState>>) -> Json<Vec<Check>> {
    let cache = state.cache.read().await;
    Json(views::checks(&cache))
}

#[derive(Debug, Deserialize)]
struct RangeQuery {
    #[serde(default)]
    range: Option<String>,
}

#[derive(Debug, Serialize)]
struct Points {
    unit: String,
    points: Vec<[f64; 2]>,
}

#[derive(Debug, Serialize)]
struct TrafficPoints {
    unit: String,
    rx: Vec<[f64; 2]>,
    tx: Vec<[f64; 2]>,
}

#[derive(Debug, Default, Serialize)]
struct Series {
    #[serde(skip_serializing_if = "Option::is_none")]
    cpu: Option<Points>,
    #[serde(skip_serializing_if = "Option::is_none")]
    memory: Option<Points>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<Points>,
    #[serde(skip_serializing_if = "Option::is_none")]
    network: Option<TrafficPoints>,
    #[serde(skip_serializing_if = "Option::is_none")]
    latency: Option<Points>,
}

#[derive(Debug, Serialize)]
struct DetailResponse {
    device: DeviceView,
    range: String,
    series: Series,
}

async fn device_detail(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Query(query): Query<RangeQuery>,
) -> Result<Json<DetailResponse>, (StatusCode, String)> {
    let (range, seconds, points) = parse_range(query.range.as_deref());

    let (device, agent_url, netdata_url, latency, temp_chart) = {
        let cache = state.cache.read().await;
        let device = views::devices(&state.config, &cache)
            .into_iter()
            .find(|device| device.id == id)
            .ok_or_else(|| (StatusCode::NOT_FOUND, "device not found".to_string()))?;
        let config_device = state.config.devices.iter().find(|device| device.id == id);
        let agent_url = config_device.and_then(|device| device.agent_url.clone());
        let netdata_url = config_device.and_then(|device| device.netdata_url.clone());
        let latency = config_device
            .and_then(|device| device.mesh_ip.clone())
            .and_then(|ip| cache.latency_history.get(&ip).cloned())
            .unwrap_or_default();
        let temp_chart = cache
            .hosts
            .get(&id)
            .and_then(|snapshot| snapshot.temp_chart.clone());
        (device, agent_url, netdata_url, latency, temp_chart)
    };

    let mut series = Series::default();

    if agent_url.is_some() {
        let until = now_epoch();
        let since = until - seconds;
        let bucket = (seconds / points as i64).max(1);

        if let Ok(points) = state.store.series(&id, "cpu", since, until, bucket) {
            if !points.is_empty() {
                series.cpu = Some(Points {
                    unit: "%".to_string(),
                    points,
                });
            }
        }
        if let Ok(points) = state.store.series(&id, "mem_used", since, until, bucket) {
            if !points.is_empty() {
                series.memory = Some(Points {
                    unit: "MiB".to_string(),
                    points,
                });
            }
        }
        if let Ok(points) = state.store.series(&id, "temp", since, until, bucket) {
            if !points.is_empty() {
                series.temperature = Some(Points {
                    unit: "°C".to_string(),
                    points,
                });
            }
        }

        let rx = state
            .store
            .series(&id, "net_rx", since, until, bucket)
            .unwrap_or_default();
        let tx = state
            .store
            .series(&id, "net_tx", since, until, bucket)
            .unwrap_or_default();
        if !rx.is_empty() || !tx.is_empty() {
            series.network = Some(TrafficPoints {
                unit: "B/s".to_string(),
                rx,
                tx,
            });
        }
    } else if let Some(base) = netdata_url {
        if let Ok((_labels, rows)) = data(&state, &base, "system.cpu", seconds, points).await {
            let points = cpu_points(&rows);
            if !points.is_empty() {
                series.cpu = Some(Points {
                    unit: "%".to_string(),
                    points,
                });
            }
        }

        if let Ok((labels, rows)) = data(&state, &base, "system.ram", seconds, points).await {
            let points = ram_points(&labels, &rows);
            if !points.is_empty() {
                series.memory = Some(Points {
                    unit: "MiB".to_string(),
                    points,
                });
            }
        }

        let mut network = data(&state, &base, "net.easytier0", seconds, points).await;
        if network.is_err() {
            network = data(&state, &base, "system.net", seconds, points).await;
        }
        if let Ok((labels, rows)) = network {
            let (rx, tx) = net_points(&labels, &rows);
            if !rx.is_empty() || !tx.is_empty() {
                series.network = Some(TrafficPoints {
                    unit: "B/s".to_string(),
                    rx,
                    tx,
                });
            }
        }

        if let Some(chart) = temp_chart {
            if let Ok((_labels, rows)) = data(&state, &base, &chart, seconds, points).await {
                let points = temp_points(&rows);
                if !points.is_empty() {
                    series.temperature = Some(Points {
                        unit: "°C".to_string(),
                        points,
                    });
                }
            }
        }
    }

    if latency.len() >= 2 {
        let cutoff = now_epoch() as f64 - seconds as f64;
        let points: Vec<[f64; 2]> = latency
            .into_iter()
            .filter(|sample| sample.t >= cutoff)
            .map(|sample| sample.as_pair())
            .collect();
        if points.len() >= 2 {
            series.latency = Some(Points {
                unit: "ms".to_string(),
                points,
            });
        }
    }

    Ok(Json(DetailResponse {
        device,
        range: range.to_string(),
        series,
    }))
}

#[derive(Debug, Serialize)]
struct LatencySeries {
    id: String,
    name: String,
    points: Vec<[f64; 2]>,
}

#[derive(Debug, Serialize)]
struct LatencyResponse {
    series: Vec<LatencySeries>,
}

async fn mesh_latency(State(state): State<Arc<AppState>>) -> Json<LatencyResponse> {
    let (_, seconds, _) = parse_range(Some("15m"));
    let cutoff = now_epoch() as f64 - seconds as f64;
    let cache = state.cache.read().await;
    let mut series = Vec::new();

    for device in &state.config.devices {
        let Some(ip) = device.mesh_ip.as_deref() else {
            continue;
        };
        let Some(history) = cache.latency_history.get(ip) else {
            continue;
        };
        let points: Vec<[f64; 2]> = history
            .iter()
            .filter(|sample| sample.t >= cutoff)
            .map(|sample| sample.as_pair())
            .collect();
        if points.len() >= 2 {
            series.push(LatencySeries {
                id: device.id.clone(),
                name: device.name.clone(),
                points,
            });
        }
    }

    if let Some(history) = cache.latency_history.get("relay") {
        let points: Vec<[f64; 2]> = history
            .iter()
            .filter(|sample| sample.t >= cutoff)
            .map(|sample| sample.as_pair())
            .collect();
        if points.len() >= 2 {
            series.push(LatencySeries {
                id: "relay".to_string(),
                name: "公共中继".to_string(),
                points,
            });
        }
    }

    Json(LatencyResponse { series })
}

async fn mesh_traffic(State(state): State<Arc<AppState>>) -> Json<TrafficPoints> {
    let mut rx_map: BTreeMap<i64, f64> = BTreeMap::new();
    let mut tx_map: BTreeMap<i64, f64> = BTreeMap::new();

    let until = now_epoch();
    let since = until - 900;

    for device in &state.config.devices {
        if device.agent_url.is_some() {
            if let Ok(points) = state.store.series(&device.id, "net_rx", since, until, 15) {
                for point in points {
                    *rx_map.entry(point[0] as i64).or_default() += point[1].max(0.0);
                }
            }
            if let Ok(points) = state.store.series(&device.id, "net_tx", since, until, 15) {
                for point in points {
                    *tx_map.entry(point[0] as i64).or_default() += point[1].max(0.0);
                }
            }
            continue;
        }

        let Some(base) = device.netdata_url.as_deref() else {
            continue;
        };
        let Ok((labels, rows)) = data(&state, base, "net.easytier0", 900, 60).await else {
            continue;
        };
        let rx_index = labels.iter().position(|label| label == "received");
        let tx_index = labels.iter().position(|label| label == "sent");

        for row in rows {
            let Some(t) = row.first().copied().filter(|value| value.is_finite()) else {
                continue;
            };
            let bucket = ((t / 15.0).round() as i64) * 15;
            if let Some(index) = rx_index {
                if let Some(value) = row.get(index).copied().filter(|value| value.is_finite()) {
                    *rx_map.entry(bucket).or_default() += value.max(0.0) * 125.0;
                }
            }
            if let Some(index) = tx_index {
                if let Some(value) = row.get(index).copied().filter(|value| value.is_finite()) {
                    *tx_map.entry(bucket).or_default() += (-value).max(0.0) * 125.0;
                }
            }
        }
    }

    Json(TrafficPoints {
        unit: "B/s".to_string(),
        rx: rx_map
            .into_iter()
            .map(|(t, value)| [t as f64, value])
            .collect(),
        tx: tx_map
            .into_iter()
            .map(|(t, value)| [t as f64, value])
            .collect(),
    })
}

fn parse_range(range: Option<&str>) -> (&'static str, i64, u32) {
    match range.unwrap_or("15m") {
        "1h" => ("1h", 3600, 120),
        "6h" => ("6h", 21600, 240),
        _ => ("15m", 900, 60),
    }
}

fn cpu_points(rows: &[Vec<f64>]) -> Vec<[f64; 2]> {
    rows.iter()
        .rev()
        .filter_map(|row| {
            let t = *row.first()?;
            if !t.is_finite() {
                return None;
            }
            let total: f64 = row
                .iter()
                .skip(1)
                .filter(|value| value.is_finite())
                .copied()
                .sum();
            Some([t, total.clamp(0.0, 100.0)])
        })
        .collect()
}

fn ram_points(labels: &[String], rows: &[Vec<f64>]) -> Vec<[f64; 2]> {
    let Some(index) = labels.iter().position(|label| label == "used") else {
        return Vec::new();
    };
    rows.iter()
        .rev()
        .filter_map(|row| {
            let t = *row.first()?;
            let value = *row.get(index)?;
            (t.is_finite() && value.is_finite()).then_some([t, value])
        })
        .collect()
}

fn net_points(labels: &[String], rows: &[Vec<f64>]) -> (Vec<[f64; 2]>, Vec<[f64; 2]>) {
    let rx_index = labels.iter().position(|label| label == "received");
    let tx_index = labels.iter().position(|label| label == "sent");
    let mut rx = Vec::new();
    let mut tx = Vec::new();

    for row in rows.iter().rev() {
        let Some(t) = row.first().copied().filter(|value| value.is_finite()) else {
            continue;
        };
        if let Some(index) = rx_index {
            if let Some(value) = row.get(index).copied().filter(|value| value.is_finite()) {
                rx.push([t, value.max(0.0) * 125.0]);
            }
        }
        if let Some(index) = tx_index {
            if let Some(value) = row.get(index).copied().filter(|value| value.is_finite()) {
                tx.push([t, (-value).max(0.0) * 125.0]);
            }
        }
    }

    (rx, tx)
}

fn temp_points(rows: &[Vec<f64>]) -> Vec<[f64; 2]> {
    rows.iter()
        .rev()
        .filter_map(|row| {
            let t = *row.first()?;
            let value = *row.get(1)?;
            (t.is_finite() && value.is_finite()).then_some([t, value])
        })
        .collect()
}
