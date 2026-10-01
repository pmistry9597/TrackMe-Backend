use serde::Deserialize;

#[derive(Deserialize)]
pub struct Config {
    pub port: u16,
    pub pg_port: u16,

    pub jwt_secret: String,
    pub jwt_expire_delta_hours: i64,

    pub db_url: String,
    pub db_name: String,
    pub db_username: String,
    pub db_password: String,
}