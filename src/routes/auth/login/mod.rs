use axum::{Json, Router, extract::State, routing::post};

mod model;

use crate::{error::AppResult, routes::auth::login::model::{LoginRequest, LoginResponse}, state::AppState};

pub fn export_router() -> Router<AppState> {
    Router::new()
        .route("/login", post(login_handler))
}

async fn login_handler(
        State(app_state) : State<AppState>,
        Json(login_request) : Json<LoginRequest>
    ) -> AppResult<Json<LoginResponse>>
{
    tracing::info!("Incoming request: {:?}", login_request); // Should not show password due to manual Debug impl

    let response = LoginResponse {
        jwt_token: "You shouldn't see this from debug!".into(),
    };
    tracing::info!("Response: {:?}", response); // Should not show password due to manual Debug impl
    Ok(Json(response))
}