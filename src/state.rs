use std::time::Duration;

use anyhow::Context;
use argon2::{Argon2, PasswordHasher};
use sqlx::{PgPool, postgres::{PgConnectOptions, PgPoolOptions}};

use crate::{auth::claims::JwtSecret, temp_constants::{DATABASE_NAME, DATABASE_PASS, DATABASE_URL, DATABASE_USER, JWT_SECRET}};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,

    // Auth
    pub jwt_secret: JwtSecret,
    pub dummy_pass_hash: String, // This is to prevent timing attacks to discover which usernames exists
}

impl AppState {
    pub async fn init() -> anyhow::Result<Self> {
        // PasswordHasher
        let dummy_pass_hash = Argon2::default()
            .hash_password(b"dummy-password")
            .context("Failed to create dummy password hash") ?
            .to_string();

        Ok(Self {
            pool: init_pg_pool()
                .await 
                .context("Failed to initialize AppState") ?,
            
            jwt_secret: JWT_SECRET.clone(),
            dummy_pass_hash,
        })
    }
}

async fn init_pg_pool() -> anyhow::Result<PgPool> {
    let pg_port = 5432;
    // TODO: pull these from .env, especially username and password!
    let conn_opts = PgConnectOptions::new()
        .host(DATABASE_URL)
        .database(DATABASE_NAME)
        .port(pg_port)
        .username(DATABASE_USER)
        .password(DATABASE_PASS)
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