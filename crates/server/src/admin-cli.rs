use std::path::PathBuf;

use clap::{Args, Subcommand};

use crate::access::device_cli::{DeviceCommand, run_device};
use crate::access::pair_terminal_choice::{ask_on_terminal, choice_of, grant_for};
use crate::access::pair_url::{DEFAULT_PAIR_HOST, pair_url};
use crate::acp::cli::{AcpCommand, run_acp};
use crate::maintenance::cli::{CompactArgs, StatusArgs, run_compact, run_status};
use crate::maintenance::doctor::{DoctorArgs, run_doctor};
use crate::maintenance::list::{ChatsArgs, ProjectsArgs, run_chats, run_projects};
use crate::maintenance::schedules::{SchedulesArgs, run_schedules};
use crate::maintenance::scripts::{ScriptsArgs, run_scripts};
use crate::maintenance::service::{ServiceCommand, run_service};
use crate::maintenance::show::{ChatArgs, WorktreesArgs, run_chat, run_worktrees};
use crate::maintenance::sync_path::{SyncPathArgs, run_sync_path};
use crate::peer::cli::{PeerCommand, run_peer};
use crate::rebuild::projections::rebuild_projections;
use crate::secrets::env_cli::{ProjectEnvCommand, run_project_env};
use crate::serve_cli::resolve_data_dir;
use crate::store::backup::backup_database;
use crate::store::restore::restore_database;
use crate::update::rollback_restore::roll_back;

#[derive(Debug, Subcommand)]
pub enum AdminCommand {
    #[command(about = "Snapshot the database to a new file; safe while serving")]
    Backup(BackupArgs),
    #[command(about = "Replace the database with a backup; the server must be stopped")]
    Restore(RestoreArgs),
    #[command(
        about = "Put back the version and database kept before the last update; server stopped"
    )]
    Rollback(RebuildArgs),
    #[command(about = "Print a one-use pairing link (10 minutes) for a new device")]
    Pair(PairArgs),
    #[command(subcommand, about = "Mint, list and revoke device tokens")]
    Device(DeviceCommand),
    #[command(subcommand, about = "Peers this server forwards to, as a hub")]
    Peer(PeerCommand),
    #[command(
        subcommand,
        about = "ACP agents Markhor can run, like Hermes or Gemini CLI"
    )]
    Acp(AcpCommand),
    #[command(about = "Rebuild blocks, states and search from the journal; server stopped")]
    Rebuild(RebuildArgs),
    #[command(about = "Show whether the server runs, its store and chats; no secrets")]
    Status(StatusArgs),
    #[command(about = "Shrink the database file; server stopped, no runs active")]
    Compact(CompactArgs),
    #[command(about = "Check the data folder, store, disk and the tools Markhor uses; read only")]
    Doctor(DoctorArgs),
    #[command(about = "List recent chats: id, title, agent and state; read only")]
    Chats(ChatsArgs),
    #[command(about = "List projects: id, name and folder; read only")]
    Projects(ProjectsArgs),
    #[command(about = "Show one chat: state and its latest messages; read only")]
    Chat(ChatArgs),
    #[command(about = "List live worktrees: id, branch, state, folder and chat; read only")]
    Worktrees(WorktreesArgs),
    #[command(about = "List scheduled tasks: id, name, on or off, next due in UTC; read only")]
    Schedules(SchedulesArgs),
    #[command(about = "List project scripts: project, name, timeout and command; read only")]
    Scripts(ScriptsArgs),
    #[command(
        subcommand,
        name = "project-env",
        about = "Approve or revoke the env a project's markhor.json asks for"
    )]
    ProjectEnv(ProjectEnvCommand),
    #[command(
        subcommand,
        about = "Status, start, stop or restart the background service"
    )]
    Service(ServiceCommand),
    #[command(
        name = "sync-path",
        hide = true,
        about = "Flush files or folders to disk"
    )]
    SyncPath(SyncPathArgs),
}

#[derive(Debug, Args)]
pub struct RebuildArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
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
    #[arg(
        long,
        default_value = "paired device",
        help = "Shown by markhor device list"
    )]
    pub name: String,
    #[arg(
        long,
        conflicts_with = "no_terminal",
        help = "turn the terminal on for it"
    )]
    pub terminal: bool,
    #[arg(long, help = "leave the terminal off without asking")]
    pub no_terminal: bool,
}

pub fn run_admin(command: AdminCommand) -> Result<String, String> {
    match command {
        AdminCommand::Backup(args) => backup(args),
        AdminCommand::Restore(args) => restore(args),
        AdminCommand::Rollback(args) => {
            resolve_data_dir(args.data_dir).and_then(|dir| roll_back(&dir))
        }
        AdminCommand::Pair(args) => pair(args),
        AdminCommand::Device(command) => run_device(command),
        AdminCommand::Peer(command) => run_peer(command),
        AdminCommand::Acp(command) => run_acp(command),
        AdminCommand::ProjectEnv(command) => run_project_env(command),
        AdminCommand::Rebuild(args) => rebuild(args),
        AdminCommand::Status(args) => run_status(args).map(|outcome| outcome.text),
        AdminCommand::Compact(args) => run_compact(args),
        AdminCommand::Doctor(args) => run_doctor(args).map(|outcome| outcome.text),
        AdminCommand::Chats(args) => run_chats(args),
        AdminCommand::Projects(args) => run_projects(args),
        AdminCommand::Chat(args) => run_chat(args),
        AdminCommand::Worktrees(args) => run_worktrees(args),
        AdminCommand::Schedules(args) => run_schedules(args),
        AdminCommand::Scripts(args) => run_scripts(args),
        AdminCommand::Service(command) => run_service(command).map(|outcome| outcome.text),
        AdminCommand::SyncPath(args) => run_sync_path(args),
    }
}

fn pair(args: PairArgs) -> Result<String, String> {
    let data_dir = resolve_data_dir(args.data_dir)?;
    let grant = grant_for(choice_of(args.terminal, args.no_terminal), ask_on_terminal)?;

    pair_url(&data_dir, &args.host, &args.name, grant)
}

fn rebuild(args: RebuildArgs) -> Result<String, String> {
    let data_dir = resolve_data_dir(args.data_dir)?;
    let report = rebuild_projections(&data_dir)?;

    Ok(format!(
        "rebuilt {} blocks and {} commands from {} events",
        report.blocks, report.commands, report.events
    ))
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
