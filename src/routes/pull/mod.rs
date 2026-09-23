use axum::Router;

use crate::state::AppState;

pub fn export_router() -> Router<AppState> {
    Router::new()
    // TODO: add the post handler
}