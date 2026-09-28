use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::{db::delete::util::retrieve_missing_ids_and_log_on_deletion, error::AppResult};

pub async fn delete_lift_infos(user_id: Uuid, lift_info_ids: &Vec<Uuid>, pool: &Pool<Postgres>) -> AppResult<DeleteLiftInfosResult> {
    struct DeleteResponse {
        id: Uuid,
    }

    let successful_delete_responses: Vec<_> = sqlx::query_as!(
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
                AND user_id = $2
            RETURNING id
            ;",
            lift_info_ids,
            &user_id,
        )
        .fetch_all(pool)
        .await ?;

    let missing_ids_from_given = retrieve_missing_ids_and_log_on_deletion(
        lift_info_ids, 
        successful_delete_responses.iter()
            .map(|r| r.id), 
        "lift_infos", 
        "id", 
        pool)
        .await?;

    let wrapped = DeleteLiftInfosResult {
        succeeded_ids: missing_ids_from_given,
    };

    Ok(wrapped)
}

pub struct DeleteLiftInfosResult {
    pub succeeded_ids: Vec<Uuid>,
}