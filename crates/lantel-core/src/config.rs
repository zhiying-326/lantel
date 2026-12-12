use anyhow::Context;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    #[serde(default = "default_listen")]
    pub listen: String,
    #[serde(default = "default_poll_seconds")]
    pub poll_seconds: u64,
    #[serde(default = "default_mesh_poll_seconds")]
    pub mesh_poll_seconds: u64,
    #[serde(default = "default_database_path")]
    pub database_path: String,
    #[serde(default = "default_retention_days")]
    pub retention_days: i64,
    #[serde(default)]
    pub gatus_url: Option<String>,
    #[serde(default)]
    pub easytier_cli: Option<String>,
    #[serde(default)]
    pub devices: Vec<DeviceConfig>,
    #[serde(default)]
    pub checks: Vec<CheckConfig>,
}

fn default_listen() -> String {
    "0.0.0.0:8484".to_string()
}

fn default_poll_seconds() -> u64 {
    10
}

fn default_mesh_poll_seconds() -> u64 {
    5
}

fn default_database_path() -> String {
    "/var/lib/lantel/lantel.db".to_string()
}

fn default_retention_days() -> i64 {
    30
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeviceConfig {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub mesh_ip: Option<String>,
    /// Preferred metrics source: the Lantel host agent.
    #[serde(default)]
    pub agent_url: Option<String>,
    /// Legacy Netdata endpoint, used only when `agent_url` is absent.
    #[serde(default)]
    pub netdata_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CheckConfig {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_check_group")]
    pub group: String,
    #[serde(default)]
    pub device_id: Option<String>,
    #[serde(rename = "type")]
    pub kind: String,
    pub target: String,
    #[serde(default = "default_check_interval")]
    pub interval_seconds: u64,
    #[serde(default = "default_check_timeout")]
    pub timeout_ms: u64,
    #[serde(default)]
    pub expected_status: Option<u16>,
    #[serde(default)]
    pub max_latency_ms: Option<f64>,
}

fn default_check_group() -> String {
    "services".to_string()
}

fn default_check_interval() -> u64 {
    30
}

fn default_check_timeout() -> u64 {
    3000
}

impl Config {
    pub fn load(path: &str) -> anyhow::Result<Self> {
        let raw =
            std::fs::read_to_string(path).with_context(|| format!("failed to read {path}"))?;
        let config: Config =
            toml::from_str(&raw).with_context(|| format!("invalid TOML in {path}"))?;
        Ok(config)
    }
}
