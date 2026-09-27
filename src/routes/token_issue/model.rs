use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct TokenIssueResponse {
    pub token: String,
}

#[derive(Debug, Deserialize)]
pub struct TokenIssueRequest {
    pub user_id: Uuid,
}