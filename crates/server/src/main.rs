use std::process::ExitCode;

use clap::Parser;
use markhor_server::{
    AdminCommand, Cli, CliCommand, CodedOutcome, run_admin, run_doctor, run_remote, run_service,
    run_status, serve_config, start_server,
};
use tokio::signal::unix::{SignalKind, signal};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .init();

    let args = match Cli::parse().command {
        CliCommand::Serve(args) => args,
        CliCommand::Remote(args) => return report_async(run_remote(args).await),
        CliCommand::Admin(AdminCommand::Status(status)) => return report_status(status),
        CliCommand::Admin(AdminCommand::Doctor(args)) => return report_coded(run_doctor(args)),
        CliCommand::Admin(AdminCommand::Service(command)) => {
            return report_coded(run_service(command));
        }
        CliCommand::Admin(admin) => return report(run_admin(admin)),
    };

    match serve(args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "markhor serve failed");
            ExitCode::FAILURE
        }
    }
}

fn report_async(result: Result<(), String>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => report(Err(error)),
    }
}

fn report(result: Result<String, String>) -> ExitCode {
    match result {
        Ok(output) => {
            println!("{output}");

            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("markhor: {error}");

            ExitCode::FAILURE
        }
    }
}

/* the command picks the exit code */
fn report_coded(result: Result<CodedOutcome, String>) -> ExitCode {
    match result {
        Ok(outcome) => {
            println!("{}", outcome.text);

            ExitCode::from(outcome.code)
        }
        Err(error) => report(Err(error)),
    }
}

/* exit 3: reported fine, server not running */
fn report_status(args: markhor_server::StatusArgs) -> ExitCode {
    match run_status(args) {
        Ok(outcome) => {
            println!("{}", outcome.text);

            match outcome.running {
                true => ExitCode::SUCCESS,
                false => ExitCode::from(3),
            }
        }
        Err(error) => report(Err(error)),
    }
}

async fn serve(args: markhor_server::ServeArgs) -> Result<(), String> {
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
