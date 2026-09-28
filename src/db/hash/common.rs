use futures::TryStreamExt;
use serde::{Serialize};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::{db::{hash::ResultType}, error::{AppError}};

pub async fn common_table_hash<R>(user_id: Uuid, table_name: &str, pool: &Pool<Postgres>) -> ResultType<String> 
where 
    R : for<'e> sqlx::FromRow<'e, sqlx::postgres::PgRow> + Send + Unpin + Serialize,
{
    let query_str= format!("SELECT * FROM {table_name} WHERE user_id  = $1 ORDER BY id");
    let rows = sqlx::query_as::<_, R,>(&query_str)
        .bind(user_id)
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