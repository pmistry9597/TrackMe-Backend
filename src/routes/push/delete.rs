use sqlx::{Pool, Postgres};
use uuid::Uuid;
use crate::{db::delete::{delete_lift_sets, delete_lift_infos, delete_sessions, delete_run_infos}, error::AppResult, routes::push::{model::{DeleteIds, FailedIds}, util::do_operation_with_succeeded_failed_ids}};

pub async fn perform_deletes(user_id: Uuid, delete_ids: DeleteIds, pool: &Pool<Postgres>) -> AppResult<(DeleteIds, FailedIds)> {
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
            user_id,
            &lift_sets, 
            delete_lift_sets, 
            |result| (result.succeeded_ids, vec![]), 
            &pool
        ).await ?;
    let (deleted_lift_info_ids, failed_deleted_lift_info_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Deleting lift_infos - quantity: {}", lift_infos.len()), 
            user_id,
            &lift_infos, 
            delete_lift_infos, 
            |result| (result.succeeded_ids, vec![]), 
            &pool
        ).await ?;
    let (deleted_session_ids, failed_deleted_session_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Deleting sessions - quantity: {}", sessions.len()), 
            user_id,
            &sessions, 
            delete_sessions, 
            |result| (result.succeeded_ids, vec![]), 
            &pool
        ).await ?;
    let (deleted_run_info_ids, failed_deleted_run_info_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Deleting run_infos - quantity: {}", run_infos.len()), 
            user_id,
            &run_infos, 
            delete_run_infos, 
            |result| (result.succeeded_ids, vec![]), 
            &pool
        ).await ?;

    let succeeded_ids = DeleteIds { 
        lift_sets: deleted_lift_set_ids,
        lift_infos: deleted_lift_info_ids,
        run_infos: deleted_run_info_ids, 
        sessions: deleted_session_ids,
    };

    let failed_ids = FailedIds {
        lift_sets: failed_deleted_lift_set_ids,
        lift_infos: failed_deleted_lift_info_ids,
        run_infos: failed_deleted_run_info_ids,
        sessions: failed_deleted_session_ids,
    };
    
    Ok((succeeded_ids, failed_ids))
}