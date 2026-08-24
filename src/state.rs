use sqlx::{PgPool, postgres::PgConnectOptions};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
}

impl AppState {
    pub async fn init() -> Self {
        Self {
            pool: init_pg_pool().await,
        }
    }
}

async fn init_pg_pool() -> PgPool {
    let pg_port = 5432;
    let conn_opts = PgConnectOptions::new()
        .host("localhost")
        .database("fitness")
        .port(pg_port)
        .username("user_dev")
        .password("password_dev")
        // .ssl_mode(PgSslMode::Require)
        ;

    tracing::info!("Establishing connection to Postgres DB");

    PgPool::connect_with(conn_opts)
        .await.expect("Could not connect to Postgres server??")
}