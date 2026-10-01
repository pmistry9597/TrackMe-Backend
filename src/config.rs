use serde::Deserialize;

use crate::auth::claims::JwtSecret;

#[derive(Deserialize)]
pub struct Config {
    pub port: u16,
    pub pg_port: u16,

    pub jwt_secret: JwtSecret,
    pub jwt_expire_delta_secs: i64,

    pub database_url: String,
    pub database_name: String,
    pub database_username: String,
    pub database_password: String,
}