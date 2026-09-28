use chrono::{DateTime, Utc};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::{db::model::SessionRow, error::AppResult};

pub async fn upsert_sessions(user_id: Uuid, sessions: &Vec<SingleSessionUpsert>, pool: &Pool<Postgres>) -> AppResult<UpsertSessionsResult> {
    let (filtered_sessions, excluded_sessions) = guard_sessions(sessions.iter()).await;

    if !excluded_sessions.is_empty() {
        tracing::warn!("{} sessions excluded: {:?}", excluded_sessions.len(), excluded_sessions);
    }

    let (ids, notess, starts, ends, run_info_ids, is_lifts) 
        : (Vec<Uuid>, Vec<String>, Vec<Option<DateTime<Utc>>>, Vec<Option<DateTime<Utc>>>, Vec<Option<Uuid>>, Vec<bool>)
        = filtered_sessions.into_iter()
            .map(|session| 
                (session.id, session.notes.clone(), session.start, session.end, session.run_info_id, session.is_lift)
            )
            .collect();

    struct UpsertResponse {
        id: Uuid,
    }

    let results: Vec<_ > = sqlx::query_as!(
        UpsertResponse,
        r#"
            INSERT INTO sessions
                (id, notes, start, "end", run_info_id, is_lift, user_id, updated_at)
                SELECT 
                    unnest_id, 
                    unnest_notes,
                    unnest_start, 
                    unnest_end,
                    unnest_run_info_id,
                    unnest_is_lift,
                    $7,
                    NOW()
                FROM UNNEST(
                    $1::uuid[], 
                    $2::text[],
                    $3::timestamp[],
                    $4::timestamp[],
                    $5::uuid[],
                    $6::bool[]
                ) 
                AS t(
                    unnest_id, 
                    unnest_notes,
                    unnest_start,
                    unnest_end,
                    unnest_run_info_id,
                    unnest_is_lift
                )
                ON CONFLICT (id) 
            DO UPDATE SET
                notes = EXCLUDED.notes,
                start = EXCLUDED.start,
                "end" = EXCLUDED.end,
                run_info_id = EXCLUDED.run_info_id,
                is_lift = EXCLUDED.is_lift,
                updated_at = NOW()
            WHERE
                sessions.user_id = $7
            RETURNING (id);
        "#,
        &ids,
        &notess,
        &starts as &[Option<DateTime<Utc>>],
        &ends as &[Option<DateTime<Utc>>],
        &run_info_ids as &[Option<Uuid>],
        &is_lifts,
        &user_id,
    )
    .fetch_all(pool)
    .await?;

    let succeeded = UpsertSessionsResult {
        succeeded_ids: results.into_iter()
            .map(|record| record.id)
            .collect(),
        failed_ids: excluded_sessions.into_iter()
            .map(|session| session.id)
            .collect(),
    };

    Ok(succeeded)
}

pub struct UpsertSessionsResult {
    pub succeeded_ids: Vec<Uuid>,
    pub failed_ids: Vec<Uuid>,
}

// May change this to be a wrapped type rather than just an alias.
pub type SingleSessionUpsert = SessionRow;

async fn guard_sessions<'s>(sessions: impl Iterator<Item = &'s SingleSessionUpsert>) -> (Vec<&'s SingleSessionUpsert>, Vec<&'s SingleSessionUpsert>) {
    let (filtered, excluded): (Vec<_>, Vec<_>) = sessions
        .map(|session| {
            let run_info_id_set = session.run_info_id.is_some();
            if run_info_id_set ^ session.is_lift {
                (Some(session), None)
            } else  {
                (None, Some(session))
            }
        })
        .collect();
    let filtered = filtered.into_iter().flatten().collect();
    let excluded = excluded.into_iter().flatten().collect();
    (filtered, excluded)
}