use anyhow::Context;
use axum::{Router};
use tower_http::trace::TraceLayer;

use crate::{config::Config, state::AppState};

mod lifting_types;
mod push;
mod pull;
mod checksum;
mod auth;

pub async fn create_router(config: Config) -> anyhow::Result<Router> {
    let v1_router = Router::new()
        .merge(lifting_types::export_router())
        .merge(push::export_router())
        .merge(pull::export_router())
        .merge(checksum::export_router())
        .merge(auth::export_router())        
        ;

    let router = Router::new()
        .nest("/api/v1", v1_router)

        .layer(TraceLayer::new_for_http())
        .with_state(AppState::init(config)
            .await
            .context("Failed to create router due to AppState init error")?);

    Ok(router)
}