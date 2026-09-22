use futures::TryStreamExt;
use sqlx::{Pool, Postgres};

use crate::{db::{hash::ResultType, model::SessionRow}, error::{AppError}};

pub async fn session_table_hash(pool: &Pool<Postgres>) -> ResultType<String> {
    let rows = sqlx::query_as::<_, SessionRow>(
        "SELECT * FROM sessions"
    )
    .fetch(pool);

    let hasher = rows.try_fold(
        blake3::Hasher::new(), 
        |mut acc_hasher, row| async move {
            let bin_row = bincode::serialize(&row)
                .map_err(|err| sqlx::Error::Protocol(err.to_string())) ?;

            acc_hasher.update(&bin_row);
            acc_hasher.update(&[0xFF]);

            Ok(acc_hasher)
        }
    )
    .await
    .map_err(|err| AppError::HashError(err.to_string())) ?;
    
    Ok(hasher.finalize().to_string())
}