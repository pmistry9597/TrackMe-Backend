use axum::{Json, Router, extract::State, routing::get};

use crate::{auth::extractor::AuthedUser, db::hash::perform_checksum_ops, error::AppResult, routes::checksum::model::CheckSumResponse, state::AppState};

mod model;

pub fn export_router() -> Router<AppState> {
    Router::new()
        .route("/checksum", get(checksum_handler))
}

async fn checksum_handler(
        AuthedUser(_) : AuthedUser,
        State(app_state): State<AppState>,
    ) -> AppResult<Json<CheckSumResponse>>
{
    let pool = app_state.pool;
    let checksum = perform_checksum_ops(&pool).await ?;

    Ok(Json(CheckSumResponse {
        checksum,
    } ))
}