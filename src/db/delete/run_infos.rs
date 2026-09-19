use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::{db::delete::util::retrieve_missing_ids_and_log_on_deletion, error::AppResult};

pub async fn delete_run_infos(run_info_ids: &Vec<Uuid>, pool: &Pool<Postgres>) -> AppResult<DeleteRunInfosResult> {
    struct DeleteResponse {
        id: Uuid,
    }

    let successful_delete_responses: Vec<_> = sqlx::query_as!(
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

    let missing_ids_from_given = retrieve_missing_ids_and_log_on_deletion(
        &run_info_ids, 
        successful_delete_responses.iter()
            .map(|r| r.id), 
        "run_infos", 
        "id", 
        pool)
        .await?;

    let wrapped = DeleteRunInfosResult {
        // succeeded_ids: responses.into_iter()
        //     .map(|response| response.id)
        //     .collect(),
        succeeded_ids: missing_ids_from_given,
    };

    Ok(wrapped)
}

pub struct DeleteRunInfosResult {
    pub succeeded_ids: Vec<Uuid>,
}