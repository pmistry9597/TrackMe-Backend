use axum::{Json, Router, extract::State, routing::post};

use crate::{db::{run_infos::{UpsertRunInfosResult, upsert_run_infos}, sessions::{UpsertSessionsResult, upsert_sessions}}, error::AppResult, routes::push::model::{FailedIds, PushRequest, PushResponse, UpsertedIds, Upserts}, state::AppState};

mod model;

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
    let Upserts { run_infos, sessions } = upserts;

    // Insertions - order matters to satisfy FK constraints!
    tracing::info!("Upserting run_infos - quantity: {}", run_infos.len());
    let UpsertRunInfosResult { succeeded_ids: upserted_run_info_ids } 
        = upsert_run_infos(&run_infos, &pool).await ?;
    tracing::info!("Upserting sessions - quantity: {}", sessions.len());
    let UpsertSessionsResult { succeeded_ids: upserted_session_ids, failed_ids: failed_upserted_session_ids } 
        = upsert_sessions(&sessions, &pool).await ?;

    Ok(Json(PushResponse {
        upserted_ids: UpsertedIds {
            run_infos: upserted_run_info_ids,
            sessions: upserted_session_ids,
        },
        failed_ids: FailedIds {
            run_infos: vec![],
            sessions: failed_upserted_session_ids,
        },
    }))
}