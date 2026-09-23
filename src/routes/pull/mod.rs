use axum::{Json, Router, extract::State, routing::post};

use crate::{db::pull_all::get_all_sessions, error::AppResult, routes::pull::model::{PullRequest, PullResponse}, state::AppState};

mod model;

// This route is called whenever new data is requested by client.

pub fn export_router() -> Router<AppState> {
    Router::new()
        .route("/pull", post(pull_handler))
}

async fn pull_handler(
        State(app_state) : State<AppState>,
        Json(pull_request) : Json<PullRequest>,
    ) -> AppResult<Json<PullResponse>>
{
    let pool = app_state.pool;

    let PullRequest { table_names } = pull_request;

    // Pulling sessions
    let sessions = if table_names.contains(&"sessions".into()) 
        { Some(get_all_sessions(&pool).await ?) } else { None };

    let response = PullResponse {
        sessions,
        run_infos: None,
        lift_infos: None,
        lift_sets: None,
    };
    Ok(Json(response))
}