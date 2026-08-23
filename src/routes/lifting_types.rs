use axum::{Json, Router, routing::get};
use serde::Serialize;
use uuid::Uuid;

pub fn export_router() -> Router {
    Router::new()
        .route("/get_all", get(get_all_lift_types))
}

#[derive(Serialize)]
struct LiftTypeEntry {
    id: Uuid,
    name: String,
    is_weighted: bool,
}

#[derive(Serialize)]
struct LiftingTypesResponse {
    lift_types: Vec<LiftTypeEntry>,
}

async fn get_all_lift_types() -> Json<LiftingTypesResponse> {
    let types = vec![
        LiftTypeEntry {
            id: Uuid::now_v7(),
            name: "Junho".into(),
            is_weighted: false,
        },
    ];
    let dummy_data = LiftingTypesResponse {
        lift_types: types,
    };

    tracing::info!("Responding to request woohoo");

    Json(dummy_data)
}