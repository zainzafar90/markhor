use std::path::PathBuf;

use clap::{Args, Subcommand};

use crate::access::pair_url::{DEFAULT_PAIR_HOST, pair_url};
use crate::serve_cli::resolve_data_dir;
use crate::store::backup::backup_database;
use crate::store::restore::restore_database;

#[derive(Debug, Subcommand)]
pub enum AdminCommand {
    #[command(about = "Snapshot the database to a new file; safe while serving")]
    Backup(BackupArgs),
    #[command(about = "Replace the database with a backup; the server must be stopped")]
    Restore(RestoreArgs),
    #[command(about = "Print the pairing URL from the stored token")]
    Pair(PairArgs),
}

#[derive(Debug, Args)]
pub struct BackupArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long, help = "New file to write; never overwritten")]
    pub to: PathBuf,
}

#[derive(Debug, Args)]
pub struct RestoreArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long, help = "Backup file to restore; only read")]
    pub from: PathBuf,
}

#[derive(Debug, Args)]
pub struct PairArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long, default_value = DEFAULT_PAIR_HOST, help = "HOST:PORT the phone will reach")]
    pub host: String,
}

pub fn run_admin(command: AdminCommand) -> Result<String, String> {
    match command {
        AdminCommand::Backup(args) => backup(args),
        AdminCommand::Restore(args) => restore(args),
        AdminCommand::Pair(args) => {
            resolve_data_dir(args.data_dir).and_then(|dir| pair_url(&dir, &args.host))
        }
    }
}

fn backup(args: BackupArgs) -> Result<String, String> {
    let data_dir = resolve_data_dir(args.data_dir)?;
    let report = backup_database(&data_dir, &args.to)?;

    Ok(format!(
        "backed up to {} ({} bytes)",
        report.path.display(),
        report.bytes
    ))
}

fn restore(args: RestoreArgs) -> Result<String, String> {
    let data_dir = resolve_data_dir(args.data_dir)?;
    let report = restore_database(&data_dir, &args.from)?;
    let previous = match &report.previous {
        Some(path) => format!("previous database kept at {}", path.display()),
        None => "there was no previous database".to_owned(),
    };

    Ok(format!(
        "restored {} (journal generation {}); {previous}",
        args.from.display(),
        report.generation
    ))
}
