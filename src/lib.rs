mod routes;
mod db;
mod auth;
mod state;
mod error;
mod config;

use anyhow::Context;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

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
    // TODO: incorporate production level log filter that outputs json for cloud deployment
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().compact())
        .init();
}