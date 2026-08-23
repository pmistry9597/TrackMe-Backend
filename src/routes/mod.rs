use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;

use crate::routes::lifting_types::get_all_lift_types;

mod lifting_types;

pub fn create_router() -> Router {
    Router::new()
        // TODO: turn this into a nest call: .nest("/lifting_types", lifting_types_router)
        //    - we'll make this into a router exported by lifting_types
        //    - and make the hahndler(s) private
        .route("/lifting_types/get_all", get(get_all_lift_types))

        .route("/", get(test_handler))
        .layer(TraceLayer::new_for_http())
}

pub async fn test_handler() -> String {
    "We got a a new server wooooo".into()
}