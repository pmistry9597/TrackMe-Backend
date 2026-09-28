use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::{db::{model::{LiftInfoRow, LiftSetRow, RunInfoRow, SessionRow}, pull_all::common::get_all_from_table}, error::AppResult};

pub async fn get_all_sessions(user_id: Uuid, pool: Pool<Postgres>) -> AppResult<Vec<SessionRow>> {
    get_all_from_table(user_id, "sessions", &pool).await
}

pub async fn get_all_run_infos(user_id: Uuid, pool: Pool<Postgres>) -> AppResult<Vec<RunInfoRow>> {
    get_all_from_table(user_id, "run_infos", &pool).await
}

pub async fn get_all_lift_infos(user_id: Uuid, pool: Pool<Postgres>) -> AppResult<Vec<LiftInfoRow>> {
    get_all_from_table(user_id, "lift_infos", &pool).await
}

pub async fn get_all_lift_sets(user_id: Uuid, pool: Pool<Postgres>) -> AppResult<Vec<LiftSetRow>> {
    get_all_from_table(user_id, "lift_sets", &pool).await
}