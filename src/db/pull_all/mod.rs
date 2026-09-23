use sqlx::{Pool, Postgres};

use crate::{db::model::SessionRow, error::AppResult};

pub async fn get_all_sessions(pool: &Pool<Postgres>) -> AppResult<Vec<SessionRow>> {
    let sessions: Vec<SessionRow> = 
        sqlx::query_as(
            "
            SELECT
                *
            FROM sessions;
            "
        )
        .fetch_all(pool)
        .await
        ?;
    
    Ok(sessions)
}