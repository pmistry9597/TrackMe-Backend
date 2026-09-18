use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::error::AppResult;

pub async fn delete_lift_infos(lift_info_ids: &Vec<Uuid>, pool: &Pool<Postgres>) -> AppResult<DeleteLiftInfosResult> {
    struct DeleteResponse {
        id: Uuid,
    }

    let responses: Vec<_> = sqlx::query_as!(
            DeleteResponse,
            "
            DELETE FROM lift_infos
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
            lift_info_ids,
        )
        .fetch_all(pool)
        .await ?;

    let wrapped = DeleteLiftInfosResult {
        succeeded_ids: responses.into_iter()
            .map(|response| response.id)
            .collect(),
    };

    Ok(wrapped)
}

pub struct DeleteLiftInfosResult {
    pub succeeded_ids: Vec<Uuid>,
}