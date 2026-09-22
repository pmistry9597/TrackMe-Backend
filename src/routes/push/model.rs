use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::{hash::CheckSum, upsert::{SingleLiftInfoUpsert, SingleLiftSetUpsert, SingleRunInfoUpsert, SingleSessionUpsert}};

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
    pub checksum: CheckSum,
}

#[derive(Serialize)]
pub struct UpsertedIds {
    pub lift_sets: Vec<Uuid>,
    pub lift_infos: Vec<Uuid>,
    pub run_infos: Vec<Uuid>,
    pub sessions: Vec<Uuid>,
}

#[derive(Serialize)]
pub struct FailedIds {
    pub lift_sets: Vec<Uuid>,
    pub lift_infos: Vec<Uuid>,
    pub run_infos: Vec<Uuid>,
    pub sessions: Vec<Uuid>,
}

impl FailedIds {
    pub fn chain(self: Self, other: Self) -> Self {
        Self {
            lift_sets: self.lift_sets.into_iter()
                .chain(other.lift_sets)
                .collect(),
            lift_infos: self.lift_infos.into_iter()
                .chain(other.lift_infos)
                .collect(),
            run_infos: self.run_infos.into_iter()
                .chain(other.run_infos)
                .collect(),
            sessions: self.sessions.into_iter()
                .chain(other.sessions)
                .collect(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Upserts { // Upserts for each table
    pub lift_sets: Vec<SingleLiftSetUpsert>,
    pub lift_infos: Vec<SingleLiftInfoUpsert>,
    pub run_infos: Vec<SingleRunInfoUpsert>,
    pub sessions: Vec<SingleSessionUpsert>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DeleteIds { // Ids to dete for each table
    pub lift_sets: Vec<Uuid>,
    pub lift_infos: Vec<Uuid>,
    pub run_infos: Vec<Uuid>,
    pub sessions: Vec<Uuid>,
}