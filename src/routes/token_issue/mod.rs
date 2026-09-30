use axum::{Json, Router, extract::State, routing::post};

use crate::{auth::claims::{UserId, issue_token}, error::AppResult, routes::token_issue::model::{TokenIssueRequest, TokenIssueResponse}, state::AppState};

mod model;

pub fn export_router() -> Router<AppState> {
    Router::new()
        .route("/token_issue", post(token_issue_handler))
}

async fn token_issue_handler(
        // AuthedUser(claims) : AuthedUser,
        State(app_state) : State<AppState>,
        Json(request) : Json<TokenIssueRequest>,
    ) -> AppResult<Json<TokenIssueResponse>>
{
    tracing::error!("Why is this endpoint still being used???? It should be dismantled!");

    let user_id= UserId ( request.user_id );
    let jwt_secret = app_state.jwt_secret;
    let token = issue_token(&user_id, &jwt_secret) ?;

    Ok(Json(TokenIssueResponse {
        token
    } ))
}