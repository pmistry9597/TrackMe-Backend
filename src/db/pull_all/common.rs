use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::{error::AppResult};

pub async fn get_all_from_table<R>(user_id: Uuid, table_name: &str, pool: &Pool<Postgres>) -> AppResult<Vec<R>> 
where 
    for<'r> R: sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
{
    let query_str = format!("SELECT * FROM {table_name} WHERE user_id = $1");
    let sessions: Vec<R> = 
        sqlx::query_as(&query_str)
        .bind(user_id)
        .fetch_all(pool)
        .await
        ?;
    
    Ok(sessions)
}