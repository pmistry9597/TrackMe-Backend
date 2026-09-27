use std::time::Duration;

use anyhow::Context;
use sqlx::{PgPool, postgres::{PgConnectOptions, PgPoolOptions}};

use crate::{auth::claims::JwtSecret, temp_constants::JWT_SECRET};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,

    // Auth
    pub jwt_secret: JwtSecret,
}

impl AppState {
    pub async fn init() -> anyhow::Result<Self> {
        Ok(Self {
            pool: init_pg_pool()
                .await 
                .context("Failed to initialize AppState") ?,
            
            jwt_secret: JWT_SECRET.clone(),
        })
    }
}

async fn init_pg_pool() -> anyhow::Result<PgPool> {
    let pg_port = 5432;
    // TODO: pull these from .env, especially username and password!
    let conn_opts = PgConnectOptions::new()
        .host("localhost")
        .database("fitness")
        .port(pg_port)
        .username("user_dev")
        .password("password_dev")
        // .ssl_mode(PgSslMode::Require)
        ;

    tracing::info!("Establishing connection to Postgres DB");

    PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(conn_opts)
        .await
        .context("Could not connect to Postgres server")
}