use std::path::PathBuf;

use clap::{Args, Subcommand};

use super::approvals::{approve, canonical, is_approved, revoke};
use super::env_gate::listing;
use super::env_parse::parse_env;
use crate::project::file::{FileRead, read_text};
use crate::serve_cli::resolve_data_dir;

#[derive(Debug, Subcommand)]
pub enum ProjectEnvCommand {
    #[command(about = "Show whether a project's markhor.json env is approved; read only")]
    Status(EnvArgs),
    #[command(about = "Approve exactly the env now in a project's markhor.json")]
    Approve(ApproveArgs),
    #[command(about = "Withdraw a project's env approval")]
    Revoke(EnvArgs),
}

#[derive(Debug, Args)]
pub struct EnvArgs {
    #[arg(help = "The project folder")]
    pub path: PathBuf,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct ApproveArgs {
    #[command(flatten)]
    pub target: EnvArgs,
    #[arg(
        long,
        help = "Approve after reading the list; without it nothing changes"
    )]
    pub yes: bool,
}

fn declared(root: &str) -> Result<Vec<(String, String)>, String> {
    match read_text(std::path::Path::new(root)).map_err(|error| error.to_string())? {
        FileRead::Text(text) => parse_env(&text),
        _ => Ok(Vec::new()),
    }
}

type Target = (PathBuf, String, Vec<(String, String)>);

fn target(args: &EnvArgs) -> Result<Target, String> {
    let dir = resolve_data_dir(args.data_dir.clone())?;
    let root = canonical(&args.path.to_string_lossy())?;
    let entries = declared(&root)?;

    Ok((dir, root, entries))
}

pub fn run_project_env(command: ProjectEnvCommand) -> Result<String, String> {
    match command {
        ProjectEnvCommand::Status(args) => {
            let (dir, root, entries) = target(&args)?;
            let state = match (entries.is_empty(), is_approved(&dir, &root, &entries)?) {
                (true, _) => "no env in markhor.json",
                (false, true) => "approved",
                (false, false) => "NOT approved",
            };

            Ok(format!("{root}: {state}\n{}", listing(&entries)))
        }
        ProjectEnvCommand::Approve(args) => {
            let (dir, root, entries) = target(&args.target)?;

            if entries.is_empty() {
                return Err(format!("{root} has no env in markhor.json"));
            }
            if !args.yes {
                return Ok(format!(
                    "{root} asks to set:\n{}\nNothing changed. Run again with --yes to approve exactly this list.",
                    listing(&entries)
                ));
            }

            approve(&dir, &root, &entries)?;

            Ok(format!("approved {} variable(s) for {root}", entries.len()))
        }
        ProjectEnvCommand::Revoke(args) => {
            let (dir, root, _) = target(&args)?;

            match revoke(&dir, &root)? {
                true => Ok(format!("approval removed for {root}")),
                false => Ok(format!("{root} had no approval")),
            }
        }
    }
}
