use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct SessionRow {
    pub id: Uuid,
    pub notes: String,

    pub start: Option<DateTime<Utc>>,
    pub end: Option<DateTime<Utc>>,

    pub run_info_id: Option<Uuid>,
    pub is_lift: bool,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct RunInfoRow {
    pub id: Uuid,
    pub distance: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct LiftInfoRow {
    pub id: Uuid,
    pub lift_type_id: Uuid,
    pub session_id: Uuid,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct LiftSetRow {
    pub id: Uuid,
    pub reps: i32,
    pub weight: Option<i32>,
    pub lift_info_id: Uuid,
    pub order_idx: i32,
}