use axum::{Json, Router, extract::State, routing::post};
use uuid::Uuid;
use crate::{db::{delete::{DeleteRunInfosResult, DeleteSessionsResult, delete_run_infos, delete_sessions}, upsert::{UpsertLiftInfosResult, UpsertRunInfosResult, UpsertSessionsResult, upsert_lift_infos, upsert_run_infos, upsert_sessions}}, error::AppResult, routes::push::model::{DeleteIds, FailedIds, PushRequest, PushResponse, UpsertedIds, Upserts}, state::AppState};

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

    let PushRequest { upserts, delete_ids } = push_request;

    // Upserts
    let Upserts { lift_infos, run_infos, sessions } = upserts;
    tracing::info!("Push request pending upsert counts: sessions: {}, run_infos: {}",
        sessions.len(),
        run_infos.len(),
    );

    // Insertions - order matters to satisfy FK constraints!
    let (upserted_run_info_ids, failed_upserted_run_info_ids) = if !run_infos.is_empty() {
        tracing::info!("Upserting run_infos - quantity: {}", run_infos.len());
        let UpsertRunInfosResult { succeeded_ids } 
            = upsert_run_infos(&run_infos, &pool).await ?;
        (succeeded_ids, vec![] as Vec<Uuid>)
    } else { (vec![], vec![]) };

    let (upserted_session_ids, failed_upserted_session_ids) = if !sessions.is_empty() {
        tracing::info!("Upserting sessions - quantity: {}", sessions.len());
        let UpsertSessionsResult { succeeded_ids, failed_ids } 
            = upsert_sessions(&sessions, &pool).await ?;
        (succeeded_ids, failed_ids)
    } else { (vec![], vec![]) };

    let (upserted_lift_infos, failed_upserted_lift_infos) = if !lift_infos.is_empty() {
        tracing::info!("Upserting lift_infos - quantity: {}", lift_infos.len());
        let UpsertLiftInfosResult { succeeded_ids }
            = upsert_lift_infos(&lift_infos, &pool).await ?;
        (succeeded_ids, vec![] as Vec<Uuid>)
    } else { (vec![], vec![]) };


    // Deletes
    let DeleteIds { run_infos, sessions } = delete_ids;
    tracing::info!("Push request pending delete counts: sessions: {}, run_infos: {}",
        sessions.len(),
        run_infos.len(),
    );
    
    // Deletions - order matters to satisfy FK constraints!
    let (deleted_session_ids, failed_deleted_session_ids) = if !sessions.is_empty() {
        tracing::info!("Deleting sessions - quantity: {}", sessions.len());
        let DeleteSessionsResult { succeeded_ids }
            = delete_sessions(&sessions, &pool).await ?;
        (succeeded_ids, vec![] as Vec<Uuid>)
    } else { (vec![], vec![]) };
    let (deleted_run_info_ids, failed_deleted_run_info_ids) = if !run_infos.is_empty() {
        tracing::info!("Deleting run_infos - quantity: {}", sessions.len());
        let DeleteRunInfosResult { succeeded_ids }
            = delete_run_infos(&run_infos, &pool).await ?;
        (succeeded_ids, vec![] as Vec<Uuid>)
    } else { (vec![], vec![]) };

    Ok(Json(PushResponse {
        upserted_ids: UpsertedIds {
            lift_infos: upserted_lift_infos,
            run_infos: upserted_run_info_ids,
            sessions: upserted_session_ids,
        },
        deleted_ids: DeleteIds { 
            run_infos: deleted_run_info_ids, 
            sessions: deleted_session_ids,
        },
        failed_ids: FailedIds {
            lift_infos: failed_upserted_lift_infos,
            run_infos: failed_upserted_run_info_ids.into_iter()
                .chain(failed_deleted_run_info_ids).collect(),
            sessions: failed_upserted_session_ids.into_iter()
                .chain(failed_deleted_session_ids).collect(),
        },
    }))
}