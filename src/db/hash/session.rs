use sqlx::{Pool, Postgres};

use crate::{db::{hash::{ResultType, common::common_table_hash}, model::SessionRow}};

pub async fn session_table_hash(pool: &Pool<Postgres>) -> ResultType<String> {
    common_table_hash::<SessionRow>("sessions", pool).await
}