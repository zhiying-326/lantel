mod api;
mod collectors;
mod config;
mod model;
mod store;
mod views;
mod web;

use std::sync::Arc;

use anyhow::Context;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "lantel_core=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().with_target(false))
        .init();

    let args: Vec<String> = std::env::args().collect();
    let config_path = args
        .windows(2)
        .find_map(|w| (w[0] == "--config").then(|| w[1].clone()))
        .or_else(|| std::env::var("LANTEL_CONFIG").ok())
        .unwrap_or_else(|| "/etc/lantel/config.toml".to_string());

    let config = config::Config::load(&config_path)
        .with_context(|| format!("failed to load config {config_path}"))?;
    let listen = config.listen.clone();
    tracing::info!(path = %config_path, listen = %listen, "starting lantel core");

    let state = Arc::new(model::AppState::new(config)?);
    model::spawn_collectors(state.clone());

    let app = api::router(state);
    let listener = TcpListener::bind(&listen)
        .await
        .with_context(|| format!("failed to bind {listen}"))?;
    tracing::info!("lantel core listening on http://{listen}");
    axum::serve(listener, app).await?;
    Ok(())
}
