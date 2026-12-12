use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde::Serialize;
use tokio::sync::RwLock;

use crate::config::Config;

/// One peer as seen by the local EasyTier instance.
#[derive(Debug, Clone, Serialize)]
pub struct Peer {
    pub hostname: String,
    pub mesh_ip: Option<String>,
    pub is_local: bool,
    pub is_relay: bool,
    pub latency_ms: Option<f64>,
    pub loss_pct: Option<f64>,
    pub rx_bytes: Option<u64>,
    pub tx_bytes: Option<u64>,
    pub tunnel: Option<String>,
    pub nat: Option<String>,
    pub version: Option<String>,
}

/// Snapshot of one host's Netdata state, refreshed by the netdata collector.
#[derive(Debug, Clone, Default, Serialize)]
pub struct NetdataSnapshot {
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
    pub updated_at: Option<i64>,
    pub error: Option<String>,
    #[serde(skip)]
    pub temp_chart: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Check {
    pub id: String,
    pub key: String,
    pub label: String,
    pub device_id: Option<String>,
    pub group: String,
    pub success: bool,
    pub latency_ms: Option<f64>,
    pub uptime_24h: Option<f64>,
    pub target: Option<String>,
    pub last_check: Option<String>,
    pub condition_failures: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Sample {
    pub t: f64,
    pub v: f64,
}

impl Sample {
    pub fn as_pair(self) -> [f64; 2] {
        [self.t, self.v]
    }
}

pub struct Cache {
    pub peers: Vec<Peer>,
    pub peers_updated_at: Option<i64>,
    pub gatus_checks: Vec<Check>,
    pub gatus_updated_at: Option<i64>,
    pub gatus_error: Option<String>,
    pub netdata: HashMap<String, NetdataSnapshot>,
    /// Path latency history keyed by mesh IP, recorded by the EasyTier collector.
    pub latency_history: HashMap<String, Vec<Sample>>,
    /// Last time a device was seen online, keyed by mesh IP.
    pub last_seen: HashMap<String, i64>,
    pub started_at: Instant,
}

impl Cache {
    fn new() -> Self {
        Self {
            peers: Vec::new(),
            peers_updated_at: None,
            gatus_checks: Vec::new(),
            gatus_updated_at: None,
            gatus_error: None,
            netdata: HashMap::new(),
            latency_history: HashMap::new(),
            last_seen: HashMap::new(),
            started_at: Instant::now(),
        }
    }
}

pub struct AppState {
    pub config: Config,
    pub cache: RwLock<Cache>,
    pub http: reqwest::Client,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(8))
            .user_agent(concat!("lantel-core/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("failed to build HTTP client");
        Self {
            config,
            cache: RwLock::new(Cache::new()),
            http,
        }
    }
}

pub fn spawn_collectors(state: Arc<AppState>) {
    crate::collectors::easytier::spawn(state.clone());
    crate::collectors::netdata::spawn(state.clone());
    crate::collectors::gatus::spawn(state);
}

pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn freshness(updated_at: Option<i64>, max_age_secs: i64) -> bool {
    updated_at
        .map(|t| now_epoch() - t <= max_age_secs)
        .unwrap_or(false)
}
