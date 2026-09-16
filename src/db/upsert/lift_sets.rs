use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct SingleLiftSetUpsert {
    pub reps: i32,
    pub weight: Option<i32>,
    pub lift_info_id: Uuid,
    pub order_idx: i32,
}