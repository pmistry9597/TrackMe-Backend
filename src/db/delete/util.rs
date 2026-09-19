use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::error::AppResult;

pub async fn retrieve_missing_ids_and_log_on_deletion<I>(ids: &Vec<Uuid>, successful_deleted_ids: I, table_name: &str, column_name: &str, pool: &Pool<Postgres>) -> AppResult<Vec<Uuid>> 
where
    I : Iterator<Item = Uuid>,
{
    let still_existing_ids = common_check_if_exists(ids, table_name, column_name, pool).await?;
    let missing_ids_from_given: Vec<_> = ids.iter()
        .filter(|given_id| !still_existing_ids.contains(*given_id))
        .map(|id| *id)
        .collect();

    let successful_deleted_ids: Vec<_> = successful_deleted_ids.collect();

    // Logging: whatever was not deleted in ids, we server-side warn
    let non_deleted_missing: Vec<_> = missing_ids_from_given.iter()
        .filter(|missing_id| !successful_deleted_ids.contains(missing_id))
        .map(|id| *id)
        .collect();
    if !non_deleted_missing.is_empty() {
        tracing::warn!("Given ids were already missing during delete request on table {table_name}: {:?}", 
            non_deleted_missing,
        );
    }

    Ok(missing_ids_from_given)
}

async fn common_check_if_exists(ids: &Vec<Uuid>, table_name: &str, column_name: &str, pool: &Pool<Postgres>) -> AppResult<Vec<Uuid>> {
    let response: Vec<(Uuid,)> = sqlx::query_as(
        &format!("
            SELECT
                {column_name}
            FROM {table_name}
            WHERE
            {column_name} IN (
                    SELECT unnest($1::uuid[])
                )
        ")
        )
        .bind(&ids)
        .fetch_all(pool)
        .await ?;
    
    let response = response.into_iter()
        .map(|(id,)| id)
        .collect();

    Ok(response)
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use crate::db::delete::util::common_check_if_exists;

    #[sqlx::test]
    async fn test_check_returns_nothing_if_none_exists(pool: sqlx::PgPool) -> sqlx::Result<()> {
        let fake_ids = vec![Uuid::now_v7(), Uuid::now_v7()];
        let table_name = "sessions";
        let column_name = "id";

        let results: Vec<Uuid> = common_check_if_exists(&fake_ids, table_name, column_name, &pool)
            .await.expect("Request should not fail");

        assert!(results.len() == 0);
        Ok(())
    }

    #[sqlx::test]
    async fn test_check_returns_something_if_one_exists(pool: sqlx::PgPool) -> sqlx::Result<()> {
        let table_name = "sessions";
        let column_name = "id";
        let existent_to_check = [Uuid::now_v7()];
        let existent_ids = {
            let mut l = vec![Uuid::nil()];
            l.extend_from_slice(&existent_to_check);
            l
        };
        let fake_ids = [Uuid::now_v7(), Uuid::now_v7()];
        // Insertion of test data
        sqlx::query!(
                r#"INSERT INTO sessions
                    (id, notes, start, "end", run_info_id, is_lift)
                SELECT 
                    unnest($1::uuid[]), 'Fake notes', '2026-09-09T22:06:00Z', '2026-09-10T22:06:00Z', NULL, TRUE
                "#,
                &existent_ids,
            )
            .fetch_all(&pool)
            .await ?;
        let ids = fake_ids.into_iter()
            .chain(existent_to_check).collect();

        let results: Vec<Uuid> = common_check_if_exists(&ids, table_name, column_name, &pool)
            .await.expect("Request should not fail");

        assert_eq!(results.len(), existent_to_check.len());
        assert_eq!(results, existent_to_check);
        Ok(())
    }
}