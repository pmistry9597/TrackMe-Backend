use axum::{Json, Router, extract::State, routing::post};

use crate::{db::pull_all::{get_all_run_infos, get_all_sessions}, error::AppResult, routes::pull::model::{PullRequest, PullResponse}, state::AppState};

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

    let request_requires = |name: &str| -> bool {
        table_names.contains(&name.into())
    };

    // Pulling sessions
    let sessions = if request_requires("sessions")
        { Some(get_all_sessions(&pool).await ?) } else { None };
    let run_infos = if request_requires("run_infos")
        { Some(get_all_run_infos(&pool).await ?) } else { None };

    let response = PullResponse {
        sessions,
        run_infos,
        lift_infos: None,
        lift_sets: None,
    };
    Ok(Json(response))
}