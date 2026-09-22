use sqlx::{Pool, Postgres};

use crate::{db::hash::session::session_table_hash, error::AppResult};

mod session;

pub async fn perform_checksum_ops(pool: &Pool<Postgres>) -> AppResult<()> {
    let hash = session_table_hash(pool).await ?;

    tracing::info!("Current hash of sessions table: {:?}", hash);

    Ok(())
}