use sqlx::{Pool, Postgres};

use crate::db::{hash::{ResultType, common::common_table_hash}, model::{LiftInfoRow, LiftSetRow, RunInfoRow, SessionRow}};

pub async fn session_hash(pool: &Pool<Postgres>) -> ResultType<String> {
    common_table_hash::<SessionRow>("sessions", pool).await
}

pub async fn run_infos_hash(pool: &Pool<Postgres>) -> ResultType<String> {
    common_table_hash::<RunInfoRow>("run_infos", pool).await
}

pub async fn lift_infos_hash(pool: &Pool<Postgres>) -> ResultType<String> {
    common_table_hash::<LiftInfoRow>("lift_infos", pool).await
}

pub async fn lift_sets_hash(pool: &Pool<Postgres>) -> ResultType<String> {
    common_table_hash::<LiftSetRow>("lift_sets", pool).await
}