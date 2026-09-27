use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::error::AppResult;

pub async fn do_operation_with_succeeded_failed_ids<'e, 'p, O, E, M, I, F, Fut>(log_msg: String, user_id: Uuid, items: &'e Vec<E>, operation: O, mapper: M, pool: &'p Pool<Postgres>) -> AppResult<SucceededFailed<F>>
where
    O: Fn(Uuid, &'e Vec<E>, &'p Pool<Postgres>) -> Fut,
    Fut: Future<Output = AppResult<I>>,
    M: Fn(I) -> SucceededFailed<F>,
{
    if !items.is_empty() {
        tracing::info!(log_msg);
        let result = mapper(operation(user_id, items, pool).await?);
        Ok(result)
    } else { Ok((vec![], vec![])) }
}

type SucceededFailed<F> = (Vec<F>, Vec<F>);