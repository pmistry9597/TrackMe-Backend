use axum::Router;

mod login;

use crate::state::AppState;

pub fn export_router() -> Router<AppState> {
    let auth_router = Router::new()
        .merge(login::export_router())
        ;

    Router::new()
        .nest("/auth", auth_router)
}