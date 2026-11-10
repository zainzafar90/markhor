use std::path::PathBuf;

use clap::Args;

use crate::maintenance::compact::compact_database;
use crate::maintenance::status::read_status;
use crate::maintenance::status_text::{format_bytes, status_text};
use crate::serve_cli::resolve_data_dir;

#[derive(Debug, Args)]
pub struct StatusArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long, help = "Print one JSON object")]
    pub json: bool,
}

#[derive(Debug, Args)]
pub struct CompactArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

pub struct StatusOutcome {
    pub text: String,
    pub running: bool,
}

pub fn run_status(args: StatusArgs) -> Result<StatusOutcome, String> {
    let report = read_status(&resolve_data_dir(args.data_dir)?)?;
    let text = match args.json {
        true => serde_json::to_string_pretty(&report)
            .map_err(|error| format!("cannot encode status: {error}"))?,
        false => status_text(&report),
    };

    Ok(StatusOutcome {
        text,
        running: report.running,
    })
}

pub fn run_compact(args: CompactArgs) -> Result<String, String> {
    let report = compact_database(&resolve_data_dir(args.data_dir)?)?;

    Ok(format!(
        "compacted the store: {} -> {} ({} before, {} after)",
        format_bytes(report.before),
        format_bytes(report.after),
        report.before,
        report.after
    ))
}
