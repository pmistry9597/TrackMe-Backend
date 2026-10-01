use std::sync::LazyLock;
use chrono::TimeDelta;

use crate::auth::claims::JwtSecret;

// This whole file needs to be removed during deployment, replace with secure means like .env vars

pub static JWT_EXP_DELTA: TimeDelta = chrono::Duration::hours(24 * 5);
pub static JWT_SECRET: LazyLock<JwtSecret> = LazyLock::new(|| JwtSecret::new("dfklad".into())); // This needs to be replace with an actaul strong key! use openssl

pub static DATABASE_URL: &'static str = "localhost";
pub static DATABASE_NAME: &'static str = "fitness";
pub static DATABASE_USER: &'static str = "user_dev";
pub static DATABASE_PASS: &'static str = "password_dev";