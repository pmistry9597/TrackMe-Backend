use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::db::{hash::{ResultType, common::common_table_hash}, model::{LiftInfoRow, LiftSetRow, RunInfoRow, SessionRow}};

pub async fn session_hash(user_id: Uuid, pool: &Pool<Postgres>) -> ResultType<String> {
    common_table_hash::<SessionRow>(user_id, "sessions", pool).await
}

pub async fn run_infos_hash(user_id: Uuid, pool: &Pool<Postgres>) -> ResultType<String> {
    common_table_hash::<RunInfoRow>(user_id, "run_infos", pool).await
}

pub async fn lift_infos_hash(user_id: Uuid, pool: &Pool<Postgres>) -> ResultType<String> {
    common_table_hash::<LiftInfoRow>(user_id, "lift_infos", pool).await
}

pub async fn lift_sets_hash(user_id: Uuid, pool: &Pool<Postgres>) -> ResultType<String> {
    common_table_hash::<LiftSetRow>(user_id, "lift_sets", pool).await
}