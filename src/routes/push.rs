use axum::{Json, Router, routing::post};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{error::AppResult, state::AppState};

pub fn export_router() -> Router<AppState> {
    Router::new()
        .route("/push", post(push_handler))
}

async fn push_handler(Json(push_request): Json<PushRequest>) -> AppResult<Json<PushResponse>> {
    tracing::info!("Push handler request: {:?}", push_request);

    Ok(Json(PushResponse {  }))
}

#[derive(Debug, Deserialize)]
struct PushRequest {
    upserts: Upserts,
}

#[derive(Serialize)]
struct PushResponse {

}

#[derive(Debug, Deserialize)]
struct Upserts { // Upserts for each table to make
    // sessions: Vec<SingleSessionUpsert>,
    run_infos: Vec<SingleRunInfoUpsert>,
}

#[derive(Debug, Deserialize)]
struct SingleRunInfoUpsert {
    id: Uuid,
    distance: Option<f64>,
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