use serde::Deserialize;
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::error::AppResult;

pub async fn upsert_lift_infos(lift_infos: &Vec<SingleLiftInfoUpsert>, pool: &Pool<Postgres>) -> AppResult<UpsertLiftInfosResult> {
    let ids: Vec<Uuid> = lift_infos.iter()
        .map(|info| info.id)
        .collect();
    let lift_type_ids: Vec<Uuid> = lift_infos.iter()
        .map(|info| info.lift_type_id)
        .collect();
    let session_ids: Vec<Uuid> = lift_infos.iter()
        .map(|info| info.session_id)
        .collect();

    struct UpsertResponse {
        id: Uuid,
    }

    // This query is interesting:
    //      - Takes vec of entries as batch
    //      - Unnests using PG commands
    //      - Updates rather than insert if id is not unique
    let results: Vec<_ > = sqlx::query_as!(
            UpsertResponse,
            r#"
            INSERT INTO lift_infos
                (id, lift_type_id, session_id, updated_at)
                SELECT unnested_id, unnested_lift_type_id, unnested_session_id, NOW()
                FROM UNNEST(
                    $1::uuid[], 
                    $2::uuid[],
                    $3::uuid[]
                ) 
                AS t(unnested_id, unnested_lift_type_id, unnested_session_id)
                ON CONFLICT (id) 
            DO UPDATE SET
                lift_type_id = EXCLUDED.lift_type_id,
                session_id = EXCLUDED.session_id,
                updated_at = NOW()
            RETURNING (id);
        "#,
        &ids,
        &lift_type_ids,
        &session_ids,
        )
        .fetch_all(pool)
        .await?;

    let succeeded = UpsertLiftInfosResult {
        succeeded_ids: results.into_iter()
            .map(|record| record.id)
            .collect(),
    };

    Ok(succeeded)
}

pub struct UpsertLiftInfosResult {
    pub succeeded_ids: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct SingleLiftInfoUpsert {
    pub id: Uuid,
    pub lift_type_id: Uuid,
    pub session_id: Uuid,
}