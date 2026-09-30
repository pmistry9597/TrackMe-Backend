use argon2::{Argon2, PasswordHash, PasswordVerifier, password_hash};
use axum::{Json, Router, extract::State, routing::post};

mod model;

use crate::{auth::claims::{UserId, issue_token}, db::auth::get_user_entry, error::{AppError, AppResult}, routes::auth::login::model::{LoginRequest, LoginResponse}, state::AppState};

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

    let argon2 = Argon2::default();
    let reference_hash = PasswordHash::new(&entry.password_hash)
        .map_err(|err| AppError::SystemValidationError(err.to_string())) ?;
    
    argon2.verify_password(login_request.password.as_ref(), &reference_hash)
        .map_err(|err| match err {
            password_hash::Error::PasswordInvalid => AppError::ValidationError,
            _ => AppError::SystemValidationError(err.to_string()),
        }) ?;
    
    let user_id= UserId(entry.id);
    let jwt_secret = app_state.jwt_secret;
    let token = issue_token(&user_id, &jwt_secret) ?;
    
    Ok(Json(LoginResponse { 
        jwt_token: token,
    }))
}