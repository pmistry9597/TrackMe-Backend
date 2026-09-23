use serde::{Deserialize, Serialize};

use crate::db::model::{LiftInfoRow, LiftSetRow, RunInfoRow, SessionRow};

#[derive(Debug, Deserialize)]
pub struct PullRequest {
    pub table_names: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct PullResponse {
    pub sessions: Option<SessionRow>,
    pub run_infos: Option<RunInfoRow>,
    pub lift_infos: Option<LiftInfoRow>,
    pub lift_sets: Option<LiftSetRow>,
}