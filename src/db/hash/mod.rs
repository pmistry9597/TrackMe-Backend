use serde::Serialize;
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::{db::hash::for_table::{lift_infos_hash, lift_sets_hash, run_infos_hash, session_hash}, error::AppResult};

mod for_table;
mod common;

// This is so transferring this code to client is not cumbersome as error type is different;
type ResultType<T> = AppResult<T>;

#[derive(Serialize)]
pub struct CheckSum {
    sessions: String,
    run_infos: String,
    lift_infos: String,
    lift_sets: String,
}

pub async fn perform_checksum_ops(user_id: Uuid, pool: &Pool<Postgres>) -> ResultType<CheckSum> {
    let sessions = session_hash(user_id, pool).await ?;
    let run_infos = run_infos_hash(user_id, pool).await ?;
    let lift_infos = lift_infos_hash(user_id, pool).await ?;
    let lift_sets = lift_sets_hash(user_id, pool).await ?;

    tracing::info!("Current hash of sessions table: {:?}", sessions);
    tracing::info!("Current hash of run_infos table: {:?}", run_infos);
    tracing::info!("Current hash of lift_infos table: {:?}", lift_infos);
    tracing::info!("Current hash of lift_sets table: {:?}", lift_sets);

    let checksum = CheckSum {
        sessions,
        run_infos,
        lift_infos,
        lift_sets,
    };
    Ok(checksum)
}