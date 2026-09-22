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