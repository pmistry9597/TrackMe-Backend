use axum::{Json, Router, extract::State, routing::post};
use crate::{auth::{claims::{extract_user_uuid_from_claims}, extractor::AuthedUser}, db::hash::perform_checksum_ops, error::{AppResult}, routes::push::{delete::perform_deletes, model::{PushRequest, PushResponse}, upsert::perform_upserts}, state::AppState};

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
    let user_id = extract_user_uuid_from_claims(claims) ?;

    // tracing::error!("Incoming request {:?}", push_request);
    let PushRequest { upserts, delete_ids } = push_request;

    let (upserted_ids, failed_upserted_ids) = perform_upserts(user_id, upserts, &pool).await ?;
    let (deleted_ids, failed_deleted_ids) = perform_deletes(user_id, delete_ids, &pool).await ?;

    let checksum = perform_checksum_ops(user_id, &pool).await ?;
    
    Ok(Json(PushResponse {
        upserted_ids,
        deleted_ids,
        failed_ids: failed_upserted_ids.chain(failed_deleted_ids),
        
        checksum,
    }))
}