use axum::{Json, Router, routing::get};
use serde::Serialize;
use uuid::Uuid;
use sqlx::{PgPool, postgres::PgConnectOptions, prelude::FromRow};

use crate::state::AppState;

pub fn export_router() -> Router<AppState> {
    Router::new()
        .route("/get_all", get(get_all_lift_types))
}

#[derive(Debug, Serialize, FromRow)]
struct LiftTypeEntry {
    id: Uuid,
    name: String,
    is_weighted: bool,

    // created_at: Option<NaiveDateTime>,
}

#[derive(Serialize)]
struct LiftingTypesResponse {
    lift_types: Vec<LiftTypeEntry>,
}

async fn get_all_lift_types() -> Json<LiftingTypesResponse> {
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
    let pool = PgPool::connect_with(conn_opts)
        .await.expect("Could not connect to Postgres server??");

    tracing::info!("Pulling from Postgres DB");
    let lift_types: Vec<LiftTypeEntry> = 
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

    let response = 
        LiftingTypesResponse {
            lift_types
        };   

    Json(response)
}