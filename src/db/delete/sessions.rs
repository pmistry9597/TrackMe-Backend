use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::{db::delete::util::{retrieve_missing_ids_and_log_on_deletion}, error::AppResult};

pub async fn delete_sessions(user_id: Uuid, session_ids: &Vec<Uuid>, pool: &Pool<Postgres>) -> AppResult<DeleteSessionsResult> {
    struct DeleteResponse {
        id: Uuid,
    }

    let successful_delete_responses: Vec<_> = sqlx::query_as!(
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
                AND user_id = $2
            RETURNING id
            ;",
            session_ids,
            &user_id,
        )
        .fetch_all(pool)
        .await ?;
    
    let missing_ids_from_given = retrieve_missing_ids_and_log_on_deletion(
        session_ids, 
        successful_delete_responses.iter()
            .map(|r| r.id), 
        "sessions", 
        "id", 
        pool)
        .await?;

    let wrapped = DeleteSessionsResult {
        succeeded_ids: missing_ids_from_given,
    };

    Ok(wrapped)
}

pub struct DeleteSessionsResult {
    pub succeeded_ids: Vec<Uuid>,
}