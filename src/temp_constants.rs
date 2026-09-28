use std::sync::LazyLock;
use chrono::TimeDelta;

use crate::auth::claims::JwtSecret;

pub static JWT_EXP_DELTA: TimeDelta = chrono::Duration::hours(24);
pub static JWT_SECRET: LazyLock<JwtSecret> = LazyLock::new(|| JwtSecret::new("dfklad".into()));

pub static DATABASE_URL: &'static str = "localhost";
pub static DATABASE_USER: &'static str = "user_dev";
pub static DATABASE_PASS: &'static str = "password_dev";