use anyhow::Context;
use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;

use crate::state::AppState;

mod lifting_types;
mod push;

pub async fn create_router() -> anyhow::Result<Router> {
    let v1_router = Router::new()
        .merge(lifting_types::export_router())
        .merge(push::export_router());

    let router = Router::new()
        .nest("/api/v1", v1_router)

        .route("/", get(test_handler))

        .layer(TraceLayer::new_for_http())
        .with_state(AppState::init()
            .await
            .context("Failed to create router due to AppState init error")?);

    Ok(router)
}

pub async fn test_handler() -> String {
    "We got a a new server wooooo".into()
}