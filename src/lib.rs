use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};


pub fn new_app() -> Router {
    Router::new()
        .route("/", get(test_handler))
        .layer(TraceLayer::new_for_http())
}

pub fn init_logging() {
    // TODO: incorporate production level log filter that outputs json for cloud deployment
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().compact())
        .init();
}

pub async fn test_handler() -> String {
    "We got a a new server wooooo".into()
}