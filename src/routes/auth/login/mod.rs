use axum::{Json, Router, extract::State, routing::post};

mod model;

use crate::{db::auth::get_user_entry, error::{AppError, AppResult}, routes::auth::login::model::{LoginRequest, LoginResponse}, state::AppState};

pub fn export_router() -> Router<AppState> {
    Router::new()
        .route("/login", post(login_handler))
}

async fn login_handler(
        State(app_state) : State<AppState>,
        Json(login_request) : Json<LoginRequest>
    ) -> AppResult<Json<LoginResponse>>
{
    // tracing::info!("Incoming request: {:?}", login_request); // Should not show password due to manual Debug impl
    let pool = app_state.pool;

    let entry = get_user_entry(&login_request.username, &pool).await
        .map_err(|err| AppError::UserNotFoundError(err.to_string())) ?;

    tracing::info!("Entry pull result {:?}", entry);

    Ok(Json(LoginResponse { 
        jwt_token: "FAKE TOKEN".into(),
    }))
}