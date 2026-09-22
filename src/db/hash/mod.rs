use sqlx::{Pool, Postgres};

use crate::{db::hash::session::session_table_hash, error::AppResult};

mod session;
mod common;

// This is so transferring this code to client is not cumbersome as error type is different;
type ResultType<T> = AppResult<T>;

pub async fn perform_checksum_ops(pool: &Pool<Postgres>) -> ResultType<()> {
    let hash = session_table_hash(pool).await ?;

    tracing::info!("Current hash of sessions table: {:?}", hash);

    Ok(())
}