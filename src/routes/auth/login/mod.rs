use axum::{Router, extract::State, routing::post};

use crate::{error::AppResult, state::AppState};

pub fn export_router() -> Router<AppState> {
    Router::new()
        .route("/login", post(login_handler))
}

async fn login_handler(
        State(app_state) : State<AppState>,
    ) -> AppResult<String>
{
    Ok("Ain't this the dandiest??? /AUTH/LOGIN ENDPOINT YAW".to_string())
}