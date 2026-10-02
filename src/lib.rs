mod routes;
mod db;
mod auth;
mod state;
mod error;
mod config;

use anyhow::Context;
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

use crate::{config::Config, routes::create_router};

pub async fn run() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let config: Config = envy::from_env()
        .context("Could not load vars from env at start") ?;

    let port = config.port;
    let app = create_router(config)
        .await ?;

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .context("Could not create TCP listener")?;

    tracing::info!("Starting listening on port {port}");

    axum::serve(listener, app)
        .await
        .context("Cannot serve?")?;

    Ok(())
}

pub fn init_logging() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,tower_http=debug"));

    let json = std::env::var("LOG_FORMAT")
        .map(|v| v == "json")
        .unwrap_or(false);

    let registry = tracing_subscriber::registry().with(filter);

    if json {
        registry.with(fmt::layer().json()).init();
    } else {
        registry.with(fmt::layer().compact().with_ansi(false)).init();
    }

    // Old color coded setup for logging:
    // tracing_subscriber::registry()
    //     .with(tracing_subscriber::fmt::layer().compact())
    //     .init();
}