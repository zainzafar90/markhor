use std::process::ExitCode;

use clap::Parser;
use tokio::signal::unix::{SignalKind, signal};
use tracing_subscriber::EnvFilter;
use zenro_server::{Cli, CliCommand, serve_config, start_server};

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .init();

    let Cli { command } = Cli::parse();
    let CliCommand::Serve(args) = command;

    match serve(args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "zenro serve failed");
            ExitCode::FAILURE
        }
    }
}

async fn serve(args: zenro_server::ServeArgs) -> Result<(), String> {
    let config = serve_config(args)?;
    let server = start_server(config)
        .await
        .map_err(|error| error.to_string())?;
    let mut terminate = signal(SignalKind::terminate()).map_err(|error| error.to_string())?;

    println!("{}", server.open_url());

    tokio::select! {
        result = tokio::signal::ctrl_c() => result.map_err(|error| error.to_string())?,
        _ = terminate.recv() => {}
    }

    server.shutdown().await;

    Ok(())
}
