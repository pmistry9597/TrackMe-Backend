use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::error::AppResult;

pub async fn delete_lift_sets(lift_set_ids: &Vec<Uuid>, pool: &Pool<Postgres>) -> AppResult<DeleteLiftSetsResult> {
    struct DeleteResponse {
        id: Uuid,
    }

    let responses: Vec<_> = sqlx::query_as!(
            DeleteResponse,
            "
            DELETE FROM lift_sets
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
            lift_set_ids,
        )
        .fetch_all(pool)
        .await ?;

    let wrapped = DeleteLiftSetsResult {
        succeeded_ids: responses.into_iter()
            .map(|response| response.id)
            .collect(),
    };

    Ok(wrapped)
}

pub struct DeleteLiftSetsResult {
    pub succeeded_ids: Vec<Uuid>,
}