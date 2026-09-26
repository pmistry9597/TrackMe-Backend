use serde::Serialize;

use crate::db::hash::CheckSum;

#[derive(Serialize)]
pub struct CheckSumResponse {
    pub checksum: CheckSum,
}