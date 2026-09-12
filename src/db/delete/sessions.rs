use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::error::AppResult;

pub async fn delete_sessions(session_ids: &Vec<Uuid>, pool: &Pool<Postgres>) -> AppResult<DeleteSessionsResult> {
    struct DeleteResponse {
        id: Uuid,
    }

    let responses: Vec<_> = sqlx::query_as!(
            DeleteResponse,
            "
            DELETE FROM sessions
            WHERE
                id IN (
                    SELECT unnested_id
                    FROM UNNEST(
                        $1::uuid[]
                    ) 
                    AS t(unnested_id)
                )
            RETURNING id
            ;",
            session_ids,
        )
        .fetch_all(pool)
        .await ?;

    let wrapped = DeleteSessionsResult {
        succeeded_ids: responses.into_iter()
            .map(|response| response.id)
            .collect(),
    };

    Ok(wrapped)
}

pub struct DeleteSessionsResult {
    pub succeeded_ids: Vec<Uuid>,
}