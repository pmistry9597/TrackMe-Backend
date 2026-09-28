use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::{db::model::LiftSetRow, error::AppResult};

pub async fn upsert_lift_sets(user_id: Uuid, lift_sets: &Vec<SingleLiftSetUpsert>, pool: &Pool<Postgres>) -> AppResult<UpsertLiftSetsResult> {
    fn collate_field<I, O>(pull_field: impl FnMut(&I) -> O, items: &Vec<I>) -> Vec<O> {
        items.iter()
            .map(pull_field)
            .collect()
    }
    let ids: Vec<Uuid> = collate_field(|set| set.id, lift_sets);
    let repss: Vec<i32> = collate_field( |set| set.reps, lift_sets);
    let weights: Vec<Option<i32>> = collate_field(|set| set.weight, lift_sets);
    let lift_info_ids: Vec<Uuid> = collate_field(|set| set.lift_info_id, lift_sets);
    let order_idx: Vec<i32> = collate_field(|set| set.order_idx, lift_sets);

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
            INSERT INTO lift_sets
                (id, reps, weight, lift_info_id, order_idx, user_id, updated_at)
                SELECT unnested_ids, unnested_reps, unnested_weight, unnested_lift_info_id, unnested_order_idx, $6, NOW()
                FROM UNNEST(
                    $1::uuid[],
                    $2::int[], 
                    $3::int[],
                    $4::uuid[],
                    $5::int[]
                ) 
                AS t(unnested_ids, unnested_reps, unnested_weight, unnested_lift_info_id, unnested_order_idx)
                ON CONFLICT (id)
            DO UPDATE SET
                reps = EXCLUDED.reps,
                weight = EXCLUDED.weight,
                lift_info_id = EXCLUDED.lift_info_id,
                order_idx = EXCLUDED.order_idx,
                updated_at = NOW()
            WHERE
                lift_sets.user_id = $6
            RETURNING id;
        "#,
        &ids,
        &repss,
        &weights as &[Option<i32>],
        &lift_info_ids,
        &order_idx,
        &user_id,
        )
        .fetch_all(pool)
        .await?;

    let succeeded = UpsertLiftSetsResult {
        succeeded_rows: results.into_iter()
            .map(|record| record.id)
            .collect(),
    };

    Ok(succeeded)
}

// pub type LiftSetByInfoIdOrder = (Uuid, i32);
pub struct UpsertLiftSetsResult {
    pub succeeded_rows: Vec<Uuid>,
}

pub type SingleLiftSetUpsert = LiftSetRow;