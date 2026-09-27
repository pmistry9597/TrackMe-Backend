use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::{db::upsert::{upsert_run_infos, upsert_sessions, upsert_lift_infos, upsert_lift_sets}, error::AppResult, routes::push::{model::{FailedIds, UpsertedIds, Upserts}, util::do_operation_with_succeeded_failed_ids}};

pub async fn perform_upserts(user_id: Uuid, upserts: Upserts, pool: &Pool<Postgres>) -> AppResult<(UpsertedIds, FailedIds)> {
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
            user_id,
            &run_infos, 
            upsert_run_infos, 
            |result| (result.succeeded_ids, vec![]), 
            pool
        ).await ?;
    let (upserted_session_ids, failed_upserted_session_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Upserting sessions - quantity: {}", sessions.len()), 
            user_id,
            &sessions, 
            upsert_sessions, 
            |result| (result.succeeded_ids, result.failed_ids), 
            pool
        ).await ?;
    let (upserted_lift_info_ids, failed_upserted_lift_info_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Upserting lift_infos - quantity: {}", lift_infos.len()), 
            user_id,
            &lift_infos, 
            upsert_lift_infos, 
            |result| (result.succeeded_ids, vec![]), 
            pool
        ).await ?;
    let (upserted_lift_set_ids, failed_upserted_lift_set_ids) =
        do_operation_with_succeeded_failed_ids(
            format!("Upserting lift_sets - quantity: {}", lift_sets.len()), 
            user_id,
            &lift_sets, 
            upsert_lift_sets, 
            |result| (result.succeeded_rows, vec![]), 
            pool
        ).await ?;
    
    let succeeded_ids = UpsertedIds {
        lift_sets: upserted_lift_set_ids,
        lift_infos: upserted_lift_info_ids,
        run_infos: upserted_run_info_ids,
        sessions: upserted_session_ids,
    };

    let failed_ids = FailedIds {
        lift_sets: failed_upserted_lift_set_ids,
        lift_infos: failed_upserted_lift_info_ids,
        run_infos: failed_upserted_run_info_ids,
        sessions: failed_upserted_session_ids,
    };
    
    Ok((succeeded_ids, failed_ids))
}