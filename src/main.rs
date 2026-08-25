use std::process::ExitCode;

use trackme_backend::{ init_logging, run };

#[tokio::main]
async fn main() -> ExitCode {
    init_logging();

    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            tracing::error!(error = %e, "Terminal error during startup");
            eprintln!("Startup failure: {e:#}");
            ExitCode::FAILURE
        },
    }
}