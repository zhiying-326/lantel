//! Lantel host agent.
//!
//! Collects host-level metrics periodically and exposes them as a read-only
//! JSON snapshot on the mesh. `lantel-core` polls `/v1/snapshot` and stores the
//! samples in its SQLite time series. The agent keeps no history itself.

use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use axum::{extract::State, routing::get, Json, Router};
use serde::Serialize;
use sysinfo::{Components, Disks, LoadAvg, Networks, System};
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Debug)]
struct Config {
    listen: String,
    interface: String,
    interval_secs: u64,
}

impl Config {
    fn from_args() -> Self {
        let mut config = Self {
            listen: "0.0.0.0:8485".to_string(),
            interface: "easytier0".to_string(),
            interval_secs: 5,
        };
        let args: Vec<String> = std::env::args().collect();
        let mut index = 1;
        while index < args.len() {
            match args[index].as_str() {
                "--listen" => {
                    if let Some(value) = args.get(index + 1) {
                        config.listen = value.clone();
                    }
                    index += 2;
                }
                "--interface" => {
                    if let Some(value) = args.get(index + 1) {
                        config.interface = value.clone();
                    }
                    index += 2;
                }
                "--interval" => {
                    if let Some(value) = args.get(index + 1).and_then(|value| value.parse().ok()) {
                        config.interval_secs = u64::max(1, value);
                    }
                    index += 2;
                }
                "--version" | "-V" => {
                    println!("lantel-agent {}", env!("CARGO_PKG_VERSION"));
                    std::process::exit(0);
                }
                "--help" | "-h" => {
                    println!(
                        "lantel-agent {}\n\nUsage: lantel-agent [--listen ADDR] [--interface NAME] [--interval SECONDS]",
                        env!("CARGO_PKG_VERSION")
                    );
                    std::process::exit(0);
                }
                _ => index += 1,
            }
        }
        config
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Snapshot {
    pub hostname: String,
    pub collected_at: i64,
    pub uptime_secs: u64,
    pub cpu_percent: f32,
    pub cores: usize,
    pub load: [f64; 3],
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub swap_used_bytes: u64,
    pub swap_total_bytes: u64,
    pub temperature_c: Option<f32>,
    pub disks: Vec<DiskUsage>,
    pub networks: Vec<NetworkUsage>,
    pub primary_interface: String,
    pub net_rx_bps: f64,
    pub net_tx_bps: f64,
    pub os: String,
    pub kernel: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DiskUsage {
    pub mount: String,
    pub file_system: String,
    pub used_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct NetworkUsage {
    pub interface: String,
    pub rx_bps: f64,
    pub tx_bps: f64,
    pub rx_bytes_total: u64,
    pub tx_bytes_total: u64,
}

struct NetSample {
    rx: u64,
    tx: u64,
    at: Instant,
}

struct Collector {
    system: System,
    networks: Networks,
    disks: Disks,
    components: Components,
    interface: String,
    last_net: HashMap<String, NetSample>,
    last_disks_refresh: Instant,
    last_components_refresh: Instant,
}

impl Collector {
    fn new(interface: String) -> anyhow::Result<Self> {
        let mut system = System::new_all()?;
        system.refresh_cpu_usage();
        system.refresh_memory();

        let mut networks = Networks::new_with_refreshed_list()?;
        networks.refresh(true);
        let now = Instant::now();
        let last_net = networks
            .iter()
            .map(|(name, data)| {
                (
                    name.to_string_lossy().into_owned(),
                    NetSample {
                        rx: data.total_received(),
                        tx: data.total_transmitted(),
                        at: now,
                    },
                )
            })
            .collect();

        let components = Components::new_with_refreshed_list()?;
        for component in &components {
            tracing::debug!(
                label = component.label(),
                temperature = ?component.temperature(),
                "temperature component"
            );
        }

        Ok(Self {
            system,
            networks,
            disks: Disks::new_with_refreshed_list()?,
            components,
            interface,
            last_net,
            last_disks_refresh: now,
            last_components_refresh: now,
        })
    }

    fn collect(&mut self) -> Snapshot {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.networks.refresh(true);

        if self.last_disks_refresh.elapsed() > Duration::from_secs(30) {
            self.disks.refresh(true);
            self.last_disks_refresh = Instant::now();
        }
        if self.last_components_refresh.elapsed() > Duration::from_secs(30) {
            self.components.refresh(true);
            self.last_components_refresh = Instant::now();
        }

        let now = Instant::now();
        let mut networks = Vec::new();
        for (name, data) in &self.networks {
            let name = name.to_string_lossy().into_owned();
            let rx = data.total_received();
            let tx = data.total_transmitted();
            let (rx_bps, tx_bps) = match self.last_net.get(&name) {
                Some(previous) if now > previous.at => {
                    let seconds = now.duration_since(previous.at).as_secs_f64().max(0.001);
                    (
                        rx.saturating_sub(previous.rx) as f64 / seconds,
                        tx.saturating_sub(previous.tx) as f64 / seconds,
                    )
                }
                _ => (0.0, 0.0),
            };
            self.last_net
                .insert(name.clone(), NetSample { rx, tx, at: now });
            networks.push(NetworkUsage {
                interface: name,
                rx_bps,
                tx_bps,
                rx_bytes_total: rx,
                tx_bytes_total: tx,
            });
        }

        let primary = networks
            .iter()
            .find(|network| network.interface == self.interface)
            .or_else(|| {
                networks
                    .iter()
                    .find(|network| network.interface.contains("easytier"))
            })
            .or_else(|| {
                networks
                    .iter()
                    .max_by(|a, b| (a.rx_bps + a.tx_bps).total_cmp(&(b.rx_bps + b.tx_bps)))
            })
            .or_else(|| networks.iter().find(|network| network.interface != "lo"))
            .or_else(|| networks.first());

        let disks = self
            .disks
            .iter()
            .filter_map(|disk| {
                let total = disk.total_space();
                if total == 0 {
                    return None;
                }
                let available = disk.available_space();
                Some(DiskUsage {
                    mount: disk.mount_point().to_string_lossy().into_owned(),
                    file_system: disk.file_system().to_string_lossy().into_owned(),
                    used_bytes: total.saturating_sub(available),
                    total_bytes: total,
                })
            })
            .collect();

        let load = System::load_average().unwrap_or(LoadAvg {
            one: 0.0,
            five: 0.0,
            fifteen: 0.0,
        });

        Snapshot {
            hostname: System::host_name().unwrap_or_else(|_| "unknown".to_string()),
            collected_at: now_epoch(),
            uptime_secs: System::uptime().unwrap_or(0),
            cpu_percent: self.system.global_cpu_usage().clamp(0.0, 100.0),
            cores: self.system.cpus().len(),
            load: [load.one, load.five, load.fifteen],
            memory_used_bytes: self.system.used_memory(),
            memory_total_bytes: self.system.total_memory(),
            swap_used_bytes: self.system.used_swap(),
            swap_total_bytes: self.system.total_swap(),
            temperature_c: pick_temperature(&self.components),
            disks,
            primary_interface: primary
                .map(|network| network.interface.clone())
                .unwrap_or_default(),
            net_rx_bps: primary.map(|network| network.rx_bps).unwrap_or(0.0),
            net_tx_bps: primary.map(|network| network.tx_bps).unwrap_or(0.0),
            networks,
            os: System::long_os_version().unwrap_or_else(|_| "unknown".to_string()),
            kernel: System::kernel_version().unwrap_or_default(),
        }
    }
}

fn pick_temperature(components: &Components) -> Option<f32> {
    let mut best: Option<(u8, f32)> = None;
    for component in components {
        let label = component.label().to_lowercase();
        let priority = if label.contains("package") || label.contains("tctl") {
            0
        } else if label.contains("cpu") {
            1
        } else if label.contains("core") {
            2
        } else {
            3
        };
        if let Some(value) = component.temperature() {
            if best.map(|(current, _)| priority < current).unwrap_or(true) {
                best = Some((priority, value));
            }
        }
    }
    best.map(|(_, value)| value)
}

fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

async fn health(State(snapshot): State<Arc<RwLock<Snapshot>>>) -> Json<serde_json::Value> {
    let hostname = snapshot
        .read()
        .map(|snapshot| snapshot.hostname.clone())
        .unwrap_or_else(|_| "unknown".to_string());
    Json(serde_json::json!({
        "ok": true,
        "name": "lantel-agent",
        "version": env!("CARGO_PKG_VERSION"),
        "hostname": hostname,
    }))
}

async fn snapshot_handler(State(snapshot): State<Arc<RwLock<Snapshot>>>) -> Json<Snapshot> {
    Json(
        snapshot
            .read()
            .map(|snapshot| snapshot.clone())
            .unwrap_or_default(),
    )
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "lantel_agent=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().with_target(false))
        .init();

    let config = Config::from_args();
    let snapshot = Arc::new(RwLock::new(Snapshot::default()));
    let collector_snapshot = snapshot.clone();
    let interface = config.interface.clone();
    let interval = Duration::from_secs(config.interval_secs);

    std::thread::spawn(move || {
        let mut collector = loop {
            match Collector::new(interface.clone()) {
                Ok(collector) => break collector,
                Err(error) => {
                    tracing::error!("failed to initialize collector: {error:#}");
                    std::thread::sleep(Duration::from_secs(5));
                }
            }
        };
        loop {
            let sample = collector.collect();
            if let Ok(mut guard) = collector_snapshot.write() {
                *guard = sample;
            }
            std::thread::sleep(interval);
        }
    });

    let app = Router::new()
        .route("/health", get(health))
        .route("/v1/snapshot", get(snapshot_handler))
        .with_state(snapshot);

    let listener = TcpListener::bind(&config.listen).await?;
    tracing::info!("lantel-agent listening on http://{}", config.listen);
    axum::serve(listener, app).await?;
    Ok(())
}
