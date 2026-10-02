use std::time::Duration;

use anyhow::Context;
use argon2::{Argon2, PasswordHasher};
use chrono::TimeDelta;
use sqlx::{PgPool, postgres::{PgConnectOptions, PgPoolOptions, PgSslMode}};

use crate::{auth::claims::JwtSecret, config::Config};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,

    // Auth
    pub jwt_exp_delta: TimeDelta,
    pub jwt_secret: JwtSecret,
    pub dummy_pass_hash: String, // This is to prevent timing attacks to discover which usernames exists
}

impl AppState {
    pub async fn init(config: Config) -> anyhow::Result<Self> {
        // PasswordHasher
        let dummy_pass_hash = Argon2::default()
            .hash_password(b"dummy-password")
            .context("Failed to create dummy password hash") ?
            .to_string();

        Ok(Self {
            pool: init_pg_pool(&config)
                .await 
                .context("Failed to initialize AppState") ?,
            
            jwt_exp_delta: chrono::TimeDelta::hours(config.jwt_expire_delta_hours),
            jwt_secret: JwtSecret::new(config.jwt_secret.into_bytes()),
            dummy_pass_hash,
        })
    }
}

async fn init_pg_pool(config: &Config) -> anyhow::Result<PgPool> {
    // let pg_port = 5432;
    let conn_opts = PgConnectOptions::new()
        .host(&config.db_url)
        .database(&config.db_name)
        .port(config.pg_port)
        .username(&config.db_username)
        .password(&config.db_password)
        .ssl_mode(PgSslMode::Require)
        ;

    tracing::info!("Establishing connection to Postgres DB");

    PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(conn_opts)
        .await
        .context("Could not connect to Postgres server")
}