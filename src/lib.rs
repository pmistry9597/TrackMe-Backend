mod routes;
mod db;
mod auth;
mod state;
mod error;
mod config;

use anyhow::Context;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{auth::claims::JwtSecret, config::Config, routes::create_router};

pub async fn run() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    // TODO: remove this, just a test struct
    let config = Config {
        port: 6000,
        pg_port: 5432,

        jwt_secret: JwtSecret::new("dkfja;df".into()),
        jwt_expire_delta_secs: 24 * 5,

        database_url: "localhost".into(),
        database_name: "fitness".into(),
        database_username: "user_dev".into(),
        database_password: "password_dev".into(),
    };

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