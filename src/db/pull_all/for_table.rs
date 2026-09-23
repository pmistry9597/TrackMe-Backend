use sqlx::{Pool, Postgres};

use crate::{db::{model::{RunInfoRow, SessionRow}, pull_all::common::get_all_from_table}, error::AppResult};

pub async fn get_all_sessions(pool: &Pool<Postgres>) -> AppResult<Vec<SessionRow>> {
    get_all_from_table("sessions", pool).await
}

pub async fn get_all_run_infos(pool: &Pool<Postgres>) -> AppResult<Vec<RunInfoRow>> {
    get_all_from_table("run_infos", pool).await
}