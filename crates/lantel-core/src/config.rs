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
    #[serde(default)]
    pub gatus_url: Option<String>,
    #[serde(default)]
    pub easytier_cli: Option<String>,
    #[serde(default)]
    pub devices: Vec<DeviceConfig>,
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
    #[serde(default)]
    pub netdata_url: Option<String>,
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
