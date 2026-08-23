mod routes;

use axum::{Router, routing::get};
use sqlx::{PgPool, postgres::PgConnectOptions, prelude::FromRow};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

pub async fn test_sqlx() {
    let pg_port = 5432;
    let conn_opts = PgConnectOptions::new()
        .host("localhost")
        .database("fitness")
        .port(pg_port)
        .username("user_dev")
        .password("password_dev")
        // .ssl_mode(PgSslMode::Require)
        ;

    let pool = PgPool::connect_with(conn_opts)
        .await.expect("Could not connect to Postgres server??");

    #[derive(Debug, FromRow)]
    struct LiftTypeEntry {
        id: Uuid,
        name: String,
        is_weighted: bool,

        // created_at: Option<NaiveDateTime>,
    }

    let entries: Vec<LiftTypeEntry> = 
        sqlx::query_as!(
            LiftTypeEntry,
            "
            SELECT
                id, 
                name, 
                is_weighted
            FROM lift_types;
            "
        )
        .fetch_all(&pool)
        .await
        .expect("PG SQLx failed??");

    let output = entries.into_iter()
        .map(|entry| {
            format!("{:?}", entry)
        })
        .collect::<Vec<_>>();
    let output = output.join(",\n");

    // println!("Lift type entries: {:?}", entries);
    println!("All my entries <3\n: {}", output);
}

pub fn new_app() -> Router {
    Router::new()
        .route("/", get(test_handler))
        .layer(TraceLayer::new_for_http())
}

pub fn init_logging() {
    // TODO: incorporate production level log filter that outputs json for cloud deployment
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().compact())
        .init();
}

pub async fn test_handler() -> String {
    "We got a a new server wooooo".into()
}