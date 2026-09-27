use axum::{Json, Router, extract::State, routing::post};
use uuid::Uuid;
use crate::{auth::{claims::Claims, extractor::AuthedUser}, db::hash::perform_checksum_ops, error::{AppError, AppResult}, routes::push::{delete::perform_deletes, model::{PushRequest, PushResponse}, upsert::perform_upserts}, state::AppState};

mod model;
mod upsert;
mod delete;
mod util;

pub fn export_router() -> Router<AppState> {
    Router::new()
        .route("/push", post(push_handler))
}

async fn push_handler(
        AuthedUser(claims) : AuthedUser,
        State(app_state): State<AppState>,
        Json(push_request): Json<PushRequest>
    ) -> AppResult<Json<PushResponse>> 
{
    let pool = app_state.pool;
    let Claims { sub: user_id_str, exp: _ } = claims;
    let user_id = Uuid::parse_str(&user_id_str)
        .map_err(|err| AppError::UserNotFoundError(err.to_string())) ?;

    tracing::error!("Incoming request {:?}", push_request);
    let PushRequest { upserts, delete_ids } = push_request;

    let (upserted_ids, failed_upserted_ids) = perform_upserts(user_id, upserts, &pool).await ?;
    let (deleted_ids, failed_deleted_ids) = perform_deletes(user_id, delete_ids, &pool).await ?;

    let checksum = perform_checksum_ops(&pool).await ?;
    
    Ok(Json(PushResponse {
        upserted_ids,
        deleted_ids,
        failed_ids: failed_upserted_ids.chain(failed_deleted_ids),
        
        checksum,
    }))
}