use axum::{Json, Router, extract::State, routing::post};

use crate::{db::pull_all::{get_all_lift_infos, get_all_lift_sets, get_all_run_infos, get_all_sessions}, error::{AppError, AppResult}, routes::pull::model::{PullRequest, PullResponse, PullResponseTemplate}, state::AppState};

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
    let sessions = request_requires("sessions")
        .then(|| tokio::spawn(get_all_sessions(pool.clone())));
    let run_infos = request_requires("run_infos")
        .then(|| tokio::spawn(get_all_run_infos(pool.clone())));
    let lift_infos = request_requires("lift_infos")
        .then(|| tokio::spawn(get_all_lift_infos(pool.clone())));
    let lift_sets = request_requires("lift_sets")
        .then(|| tokio::spawn(get_all_lift_sets(pool.clone())));

    let response = PullResponseTemplate {
            sessions,
            run_infos,
            lift_infos,
            lift_sets,
        }
        .join_all()
        .await
        .pull_first_err()
        .map_err(|future_err| AppError::UndescribableError(future_err.to_string())) ?
        .pull_first_err() ?;
    
    Ok(Json(response))
}