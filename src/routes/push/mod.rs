use axum::{Json, Router, extract::State, routing::post};
use sqlx::{Pool, Postgres};
use crate::{db::{delete::{delete_lift_infos, delete_lift_sets, delete_run_infos, delete_sessions}, upsert::{upsert_lift_infos, upsert_lift_sets, upsert_run_infos, upsert_sessions}}, error::AppResult, routes::push::model::{DeleteIds, FailedIds, PushRequest, PushResponse, UpsertedIds, Upserts}, state::AppState};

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

    // tracing::error!("Incoming request {:?}", push_request);
    let PushRequest { upserts, delete_ids } = push_request;


    // Upserts
    let Upserts { lift_sets, lift_infos, run_infos, sessions } = upserts;
    tracing::info!("Push request pending upsert counts: lift_sets: {}, lift_infos: {}, sessions: {}, run_infos: {}",
        lift_sets.len(),
        lift_infos.len(),
        sessions.len(),
        run_infos.len(),
    );

    // tracing::error!("Upsertion of lift_infos: \n\n infos: {:?} \n\n sets: {:?}", lift_infos, lift_sets);

    let (upserted_run_info_ids, failed_upserted_run_info_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Upserting run_infos - quantity: {}", run_infos.len()), 
            &run_infos, 
            upsert_run_infos, 
            |result| (result.succeeded_ids, vec![]), 
            &pool
        ).await ?;
    let (upserted_session_ids, failed_upserted_session_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Upserting sessions - quantity: {}", sessions.len()), 
            &sessions, 
            upsert_sessions, 
            |result| (result.succeeded_ids, result.failed_ids), 
            &pool
        ).await ?;
    let (upserted_lift_info_ids, failed_upserted_lift_info_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Upserting lift_infos - quantity: {}", lift_infos.len()), 
            &lift_infos, 
            upsert_lift_infos, 
            |result| (result.succeeded_ids, vec![]), 
            &pool
        ).await ?;
    let (upserted_lift_set_ids, failed_upserted_lift_set_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Upserting lift_sets - quantity: {}", lift_sets.len()), 
            &lift_sets, 
            upsert_lift_sets, 
            |result| (result.succeeded_rows, vec![]), 
            &pool
        ).await ?;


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
    
    Ok(Json(PushResponse {
        upserted_ids: UpsertedIds {
            lift_sets: upserted_lift_set_ids,
            lift_infos: upserted_lift_info_ids,
            run_infos: upserted_run_info_ids,
            sessions: upserted_session_ids,
        },
        deleted_ids: DeleteIds { 
            lift_sets: deleted_lift_set_ids,
            lift_infos: deleted_lift_info_ids,
            run_infos: deleted_run_info_ids, 
            sessions: deleted_session_ids,
        },
        failed_ids: FailedIds {
            lift_sets: failed_upserted_lift_set_ids.into_iter()
                .chain(failed_deleted_lift_set_ids).collect(),
            lift_infos: failed_upserted_lift_info_ids.into_iter()
                .chain(failed_deleted_lift_info_ids).collect(),
            run_infos: failed_upserted_run_info_ids.into_iter()
                .chain(failed_deleted_run_info_ids).collect(),
            sessions: failed_upserted_session_ids.into_iter()
                .chain(failed_deleted_session_ids).collect(),
        },
    }))
}

type SucceededFailed<F> = (Vec<F>, Vec<F>);

async fn do_operation_with_succeeded_failed_ids<'e, 'p, O, E, M, I, F, Fut>(log_msg: String, items: &'e Vec<E>, operation: O, mapper: M, pool: &'p Pool<Postgres>) -> AppResult<SucceededFailed<F>>
where
    O: Fn(&'e Vec<E>, &'p Pool<Postgres>) -> Fut,
    Fut: Future<Output = AppResult<I>>,
    M: Fn(I) -> SucceededFailed<F>,
{
    if !items.is_empty() {
        tracing::info!(log_msg);
        let result = mapper(operation(items, pool).await?);
        Ok(result)
    } else { Ok((vec![], vec![])) }
}