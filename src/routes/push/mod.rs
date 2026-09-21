use axum::{Json, Router, extract::State, routing::post};
use crate::{db::{delete::{delete_lift_infos, delete_lift_sets, delete_run_infos, delete_sessions}}, error::AppResult, routes::push::{model::{DeleteIds, FailedIds, PushRequest, PushResponse}, upsert::perform_upserts, util::do_operation_with_succeeded_failed_ids}, state::AppState};

mod model;
mod upsert;
mod util;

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

    // tracing::error!("Incoming request {:?}", push_request);
    let PushRequest { upserts, delete_ids } = push_request;


    // Upserts
    let (upserted_ids, failed_upserted_ids) = perform_upserts(upserts, &pool).await ?;

    // Deletes
    let DeleteIds { lift_sets, lift_infos, run_infos, sessions } = delete_ids;
    tracing::info!("Push request pending delete counts: sessions: {}, run_infos: {}",
        sessions.len(),
        run_infos.len(),
    );
    
    // Deletions - order matters to satisfy FK constraints!
    let (deleted_lift_set_ids, failed_deleted_lift_set_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Deleting lift_sets - quantity: {}", lift_sets.len()), 
            &lift_sets, 
            delete_lift_sets, 
            |result| (result.succeeded_ids, vec![]), 
            &pool
        ).await ?;
    let (deleted_lift_info_ids, failed_deleted_lift_info_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Deleting lift_infos - quantity: {}", lift_infos.len()), 
            &lift_infos, 
            delete_lift_infos, 
            |result| (result.succeeded_ids, vec![]), 
            &pool
        ).await ?;
    let (deleted_session_ids, failed_deleted_session_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Deleting sessions - quantity: {}", sessions.len()), 
            &sessions, 
            delete_sessions, 
            |result| (result.succeeded_ids, vec![]), 
            &pool
        ).await ?;
    let (deleted_run_info_ids, failed_deleted_run_info_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Deleting run_infos - quantity: {}", run_infos.len()), 
            &run_infos, 
            delete_run_infos, 
            |result| (result.succeeded_ids, vec![]), 
            &pool
        ).await ?;

    let failed_deleted_ids = FailedIds {
            lift_sets: failed_deleted_lift_set_ids,
            lift_infos: failed_deleted_lift_info_ids,
            run_infos: failed_deleted_run_info_ids,
            sessions: failed_deleted_session_ids,
        };
    
    Ok(Json(PushResponse {
        upserted_ids,
        deleted_ids: DeleteIds { 
            lift_sets: deleted_lift_set_ids,
            lift_infos: deleted_lift_info_ids,
            run_infos: deleted_run_info_ids, 
            sessions: deleted_session_ids,
        },
        failed_ids: failed_upserted_ids.chain(failed_deleted_ids),
    }))
}