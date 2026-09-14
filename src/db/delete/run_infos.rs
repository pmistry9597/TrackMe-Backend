use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::error::AppResult;

pub async fn delete_run_infos(run_info_ids: &Vec<Uuid>, pool: &Pool<Postgres>) -> AppResult<DeleteRunInfosResult> {
    struct DeleteResponse {
        id: Uuid,
    }

    let responses: Vec<_> = sqlx::query_as!(
            DeleteResponse,
            "
            DELETE FROM run_infos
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
            run_info_ids,
        )
        .fetch_all(pool)
        .await ?;

    let wrapped = DeleteRunInfosResult {
        succeeded_ids: responses.into_iter()
            .map(|response| response.id)
            .collect(),
    };

    Ok(wrapped)
}

pub struct DeleteRunInfosResult {
    pub succeeded_ids: Vec<Uuid>,
}