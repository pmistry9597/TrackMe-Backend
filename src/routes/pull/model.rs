use serde::{Deserialize, Serialize};

use crate::db::model::{LiftInfoRow, LiftSetRow, RunInfoRow, SessionRow};

#[derive(Debug, Deserialize)]
pub struct PullRequest {
    pub table_names: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct PullResponse {
    pub sessions: Option<Vec<SingleSessionPull>>,
    pub run_infos: Option<Vec<SingleRunInfoPull>>,
    pub lift_infos: Option<Vec<SingleLiftInfoPull>>,
    pub lift_sets: Option<Vec<SingleLiftSetPull>>,
}

pub type SingleSessionPull = SessionRow;
pub type SingleRunInfoPull = RunInfoRow;
pub type SingleLiftInfoPull = LiftInfoRow;
pub type SingleLiftSetPull = LiftSetRow;