use anyhow::Context;
use axum::{Router};
use tower_http::trace::TraceLayer;

use crate::state::AppState;

mod lifting_types;
mod push;
mod pull;
mod checksum;
mod auth;

mod token_issue; // TODO: remove when login done, solely meant for testing

pub async fn create_router() -> anyhow::Result<Router> {
    let v1_router = Router::new()
        .merge(lifting_types::export_router())
        .merge(push::export_router())
        .merge(pull::export_router())
        .merge(checksum::export_router())
        .merge(auth::export_router())

        .merge(token_issue::export_router()) // TODO: remove this when login done!!!
        
        ;

    let router = Router::new()
        .nest("/api/v1", v1_router)

        .layer(TraceLayer::new_for_http())
        .with_state(AppState::init()
            .await
            .context("Failed to create router due to AppState init error")?);

    Ok(router)
}