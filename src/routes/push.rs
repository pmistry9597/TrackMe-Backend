use axum::{Json, Router, extract::State, routing::post};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{db::run_infos::{SingleRunInfoUpsert, UpsertRunInfosResult, upsert_run_infos}, error::AppResult, state::AppState};

pub fn export_router() -> Router<AppState> {
    Router::new()
        .route("/push", post(push_handler))
}

async fn push_handler(
        State(app_state): State<AppState>,
        Json(push_request): Json<PushRequest>
    ) -> AppResult<Json<PushResponse>> 
{
    let pool = app_state.pool;

    let PushRequest { upserts } = push_request;
    let Upserts { run_infos, } = upserts;

    // Insertions - order matters to satisfy FK constraints!
    tracing::info!("Upserting run_infos - quantity: {}", run_infos.len());
    let UpsertRunInfosResult { succeeded_ids: upserted_run_info_ids } = upsert_run_infos(&run_infos, pool).await ?;

    Ok(Json(PushResponse {
        upserted_ids: UpsertedIds {
            run_infos: upserted_run_info_ids,
        }
    }))
}

#[derive(Debug, Deserialize)]
struct PushRequest {
    upserts: Upserts,
}

#[derive(Serialize)]
struct PushResponse {
    upserted_ids: UpsertedIds,
}

#[derive(Serialize)]
struct UpsertedIds {
    run_infos: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
struct Upserts { // Upserts for each table to make
    // sessions: Vec<SingleSessionUpsert>,
    run_infos: Vec<SingleRunInfoUpsert>,
}

// #[derive(Debug, Deserialize)]
// struct SingleSessionUpsert {
//     id: Uuid,
//     notes: String,

//     start: Option<DateTime<Utc>>,
//     end: Option<DateTime<Utc>>,

//     run_info_id: Option<Uuid>,
//     is_lift: bool,
// }

// (id, notes, start, end, run_info_id, is_lift)