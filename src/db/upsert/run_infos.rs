use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::{db::model::RunInfoRow, error::AppResult};

pub async fn upsert_run_infos(user_id: Uuid, run_infos: &Vec<SingleRunInfoUpsert>, pool: &Pool<Postgres>) -> AppResult<UpsertRunInfosResult> {
    let ids: Vec<Uuid> = run_infos.iter()
        .map(|info| info.id)
        .collect();
    let distances: Vec<Option<f64>> = run_infos.iter()
        .map(|info| info.distance)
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
            INSERT INTO run_infos
                (id, distance, user_id, updated_at)
                SELECT unnested_id, unnested_distance, $3, NOW()
                FROM UNNEST(
                    $1::uuid[], 
                    $2::double precision[]
                ) 
                AS t(unnested_id, unnested_distance)
                ON CONFLICT (id) 
            DO UPDATE SET
                distance = EXCLUDED.distance,
                updated_at = NOW()
            WHERE
                run_infos.user_id = $3
            RETURNING (id);
        "#,
        &ids,
        &distances as &[Option<f64>],
        &user_id,
        )
        .fetch_all(pool)
        .await?;

    let succeeded = UpsertRunInfosResult {
        succeeded_ids: results.into_iter()
            .map(|record| record.id)
            .collect(),
    };

    Ok(succeeded)
}

pub struct UpsertRunInfosResult {
    pub succeeded_ids: Vec<Uuid>,
}

pub type SingleRunInfoUpsert = RunInfoRow;