use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::upsert::{SingleRunInfoUpsert, SingleSessionUpsert};

#[derive(Debug, Deserialize)]
pub struct PushRequest {
    pub upserts: Upserts,
    pub delete_ids: DeleteIds,
}

#[derive(Serialize)]
pub struct PushResponse {
    pub upserted_ids: UpsertedIds,
    pub deleted_ids: DeleteIds,
    pub failed_ids: FailedIds,
}

#[derive(Serialize)]
pub struct UpsertedIds {
    pub run_infos: Vec<Uuid>,
    pub sessions: Vec<Uuid>,
}

#[derive(Serialize)]
pub struct FailedIds {
    pub run_infos: Vec<Uuid>,
    pub sessions: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct Upserts { // Upserts for each table to make
    pub run_infos: Vec<SingleRunInfoUpsert>,
    pub sessions: Vec<SingleSessionUpsert>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DeleteIds { // Upserts for each table to make
    pub run_infos: Vec<Uuid>,
    pub sessions: Vec<Uuid>,
}