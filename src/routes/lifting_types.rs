use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;
use uuid::Uuid;
use sqlx::{prelude::FromRow};

use crate::{error::AppResult, state::AppState};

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

async fn get_all_lift_types(State(app_state): State<AppState>) -> AppResult<Json<LiftingTypesResponse>> {
    let pool = app_state.pool;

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
        ?;
        // .expect("PG SQLx failed??");

    let response = 
        LiftingTypesResponse {
            lift_types
        };   

    Ok(Json(response))
}