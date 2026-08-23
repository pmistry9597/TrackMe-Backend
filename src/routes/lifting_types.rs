use axum::Json;
use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize)]
pub struct LiftTypeEntry {
    id: Uuid,
    name: String,
    is_weighted: bool,
}

pub async fn get_all_lift_types() -> Json<Vec<LiftTypeEntry>> {
    let dummy_data = vec![
        LiftTypeEntry {
            id: Uuid::now_v7(),
            name: "Junho".into(),
            is_weighted: false,
        },
    ];
    Json(dummy_data)
}