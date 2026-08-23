use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;

mod lifting_types;

pub fn create_router() -> Router {
    Router::new()
        .nest("/lifting_types", lifting_types::export_router())

        .route("/", get(test_handler))
        .layer(TraceLayer::new_for_http())
}

pub async fn test_handler() -> String {
    "We got a a new server wooooo".into()
}