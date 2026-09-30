use core::fmt;

use sqlx::{Pool, Postgres};
use uuid::Uuid;

use crate::error::AppResult;

pub async fn get_user_entry(username: &str, pool: &Pool<Postgres>) -> AppResult<UserAuthEntry> {
    let entry = sqlx::query_as!(
        UserAuthEntry,
        "
        SELECT id, password_hash FROM user_auth WHERE username = $1
        ",
        &username)
        .fetch_one(pool)
        .await ?;

    Ok(entry)
}

// DO NOT do serialize on this, provides extra layer to prevent sending this struct with the sensitive hash somewhere
pub struct UserAuthEntry {
    pub id: Uuid,
    pub password_hash: String,
}

impl fmt::Debug for UserAuthEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserAuthEntry")
            .field("id", &self.id)
            .field("password_hash", &"REDACTED")
            .finish()
    }
}