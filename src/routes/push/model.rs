use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::db::run_infos::SingleRunInfoUpsert;

#[derive(Debug, Deserialize)]
pub struct PushRequest {
    pub upserts: Upserts,
}

#[derive(Serialize)]
pub struct PushResponse {
    pub upserted_ids: UpsertedIds,
}

#[derive(Serialize)]
pub struct UpsertedIds {
    pub run_infos: Vec<Uuid>,
}

#[derive(Debug, Deserialize)]
pub struct Upserts { // Upserts for each table to make
    // sessions: Vec<SingleSessionUpsert>,
    pub run_infos: Vec<SingleRunInfoUpsert>,
}

// #[derive(Debug, Deserialize)]
// pub struct SingleSessionUpsert {
//     id: Uuid,
//     notes: String,

//     start: Option<DateTime<Utc>>,
//     end: Option<DateTime<Utc>>,

//     run_info_id: Option<Uuid>,
//     is_lift: bool,
// }