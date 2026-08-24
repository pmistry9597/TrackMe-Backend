pub mod routes;
pub mod state;

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub fn init_logging() {
    // TODO: incorporate production level log filter that outputs json for cloud deployment
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer().compact())
        .init();
}