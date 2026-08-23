use trackme_backend::{ init_logging, new_app, test_sqlx };

#[tokio::main]
async fn main() {
    init_logging();

    let app = new_app();

    let port = 3000;
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await.expect("Could not create TCP listener?");

    tracing::info!("Starting listening on port {port}");

    test_sqlx().await;

    axum::serve(listener, app).await.expect("Cannot serve?");
}