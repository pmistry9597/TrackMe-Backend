use axum::{Router, routing::get};
use trackme_backend::test_handler;

#[tokio::main]
async fn main() {
    let app = new_app();

    let port = 3000;
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await.expect("Could not create TCP listener?");

    println!("Starting listening on port {port}");
    axum::serve(listener, app).await.expect("Cannot serve?");
}

fn new_app() -> Router {
    Router::new()
        .route("/", get(test_handler))
}