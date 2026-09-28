use axum::{Json, Router, extract::State, routing::get};
use serde::Serialize;

use crate::{auth::extractor::AuthedUser, db::lifting_types::{LiftCategoryEntry, LiftCategoryHierarchyEntry, LiftTypeCategoryEntry, LiftTypeEntry, get_all_lift_categories_table, get_all_lift_category_hierarchy_table, get_all_lift_type_categories_table, get_all_lift_types_table}, error::AppResult, state::AppState};

pub fn export_router() -> Router<AppState> {
    Router::new()
        .route("/lifting_types", get(get_all_lift_types))
}

#[derive(Serialize)]
struct LiftingTypesResponse {
    // TODO: Create separate struct for response vs db table struct
    //      especially if sensitive or redundant information is involved (ie. password hash or user_id)

    lift_types: Vec<LiftTypeEntry>,
    lift_categories: Vec<LiftCategoryEntry>,
    lift_category_hierarchy: Vec<LiftCategoryHierarchyEntry>,
    lift_type_categories: Vec<LiftTypeCategoryEntry>,
}

async fn get_all_lift_types(AuthedUser(_) : AuthedUser, State(app_state): State<AppState>) -> AppResult<Json<LiftingTypesResponse>> {
    let pool = app_state.pool;

    tracing::info!("Pulling from Postgres DB");

    let lift_types = get_all_lift_types_table(pool.clone()).await ?;
    let lift_categories = get_all_lift_categories_table(pool.clone()).await ?;
    let lift_category_hierarchy = get_all_lift_category_hierarchy_table(pool.clone()).await ?;
    let lift_type_categories = get_all_lift_type_categories_table(pool.clone()).await ?;

    let response = 
        LiftingTypesResponse {
            lift_types,
            lift_categories,
            lift_category_hierarchy,
            lift_type_categories,
        };   

    Ok(Json(response))
}