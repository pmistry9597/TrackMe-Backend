use axum::{Json, Router, extract::State, routing::get};

use crate::{auth::{claims::extract_user_uuid_from_claims, extractor::AuthedUser}, db::hash::perform_checksum_ops, error::AppResult, routes::checksum::model::CheckSumResponse, state::AppState};

mod model;

pub fn export_router() -> Router<AppState> {
    Router::new()
        .route("/checksum", get(checksum_handler))
}

async fn checksum_handler(
        AuthedUser(claims) : AuthedUser,
        State(app_state): State<AppState>,
    ) -> AppResult<Json<CheckSumResponse>>
{
    let pool = app_state.pool;
    let user_id = extract_user_uuid_from_claims(claims) ?;

    let checksum = perform_checksum_ops(user_id, &pool).await ?;

    Ok(Json(CheckSumResponse {
        checksum,
    } ))
}