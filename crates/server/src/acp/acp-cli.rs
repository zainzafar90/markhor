use std::ffi::OsString;
use std::path::{Path, PathBuf};

use clap::{Args, Subcommand};
use zenro_adapter_acp::AcpAgentSpec;
use zenro_contract::acp_agent::AcpAgentId;

use crate::acp::config::{add_agent, load_agents, remove_agent};
use crate::acp::presets::{PRESET_IDS, preset};
use crate::serve_cli::resolve_data_dir;

#[derive(Debug, Subcommand)]
pub enum AcpCommand {
    #[command(about = "Add or replace an ACP agent; restart the server to pick it up")]
    Add(AcpAddArgs),
    #[command(about = "List the configured ACP agents")]
    List(AcpListArgs),
    #[command(about = "Forget an ACP agent")]
    Remove(AcpRemoveArgs),
}

#[derive(Debug, Args)]
pub struct AcpAddArgs {
    #[arg(help = "Short id like hermes; a-z, 0-9 and -")]
    pub id: String,
    #[arg(
        long,
        help = "Shown in the picker (default: the preset's, else the id)"
    )]
    pub label: Option<String>,
    #[arg(
        long,
        help = "Binary name on PATH, or an absolute path; no shell runs it"
    )]
    pub command: Option<String>,
    #[arg(
        long = "arg",
        allow_hyphen_values = true,
        help = "Repeatable fixed argument"
    )]
    pub args: Vec<String>,
    #[arg(long = "env", help = "Repeatable env var name the agent may inherit")]
    pub env: Vec<String>,
    #[arg(long, help = "Confirm a preset's suggested command")]
    pub yes: bool,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct AcpListArgs {
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

#[derive(Debug, Args)]
pub struct AcpRemoveArgs {
    pub id: String,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
}

pub fn run_acp(command: AcpCommand) -> Result<String, String> {
    match command {
        AcpCommand::Add(args) => {
            let data_dir = resolve_data_dir(args.data_dir.clone())?;
            let spec = plan_add(&args, std::env::var_os("PATH"))?;
            let added = add_agent(&data_dir, spec)?;

            Ok(format!(
                "ACP agent {} saved ({} {}); restart the server to use it",
                added.id,
                added.command.display(),
                added.args.join(" ")
            ))
        }
        AcpCommand::List(args) => list(&resolve_data_dir(args.data_dir)?),
        AcpCommand::Remove(args) => {
            let id = AcpAgentId::parse(&args.id).map_err(|error| error.to_string())?;

            match remove_agent(&resolve_data_dir(args.data_dir)?, &id)? {
                true => Ok(format!("ACP agent {id} removed; restart the server")),
                false => Err(format!("no ACP agent named {id}")),
            }
        }
    }
}

fn list(data_dir: &Path) -> Result<String, String> {
    let lines: Vec<String> = load_agents(data_dir)?
        .iter()
        .map(|spec| {
            format!(
                "{}\t{}\t{} {}",
                spec.id,
                spec.label,
                spec.command.display(),
                spec.args.join(" ")
            )
        })
        .collect();

    Ok(match lines.is_empty() {
        true => "no ACP agents".to_owned(),
        false => lines.join("\n"),
    })
}

/* the command is explicit, or a preset the person confirms with --yes */
pub fn plan_add(args: &AcpAddArgs, path: Option<OsString>) -> Result<AcpAgentSpec, String> {
    let id = AcpAgentId::parse(&args.id).map_err(|error| error.to_string())?;
    let suggested = preset(id.as_str());
    let (label, command, fixed) = match (&args.command, suggested) {
        (Some(command), _) => (
            args.label.clone().unwrap_or_else(|| id.to_string()),
            command.clone(),
            args.args.clone(),
        ),
        (None, Some(suggestion)) => {
            confirm(&suggestion.line(), suggestion.note, args.yes)?;

            (
                args.label
                    .clone()
                    .unwrap_or_else(|| suggestion.label.to_owned()),
                suggestion.command.to_owned(),
                suggestion
                    .args
                    .iter()
                    .map(|arg| (*arg).to_owned())
                    .collect(),
            )
        }
        (None, None) => {
            return Err(format!(
                "give --command, or use a known id: {}",
                PRESET_IDS.join(", ")
            ));
        }
    };

    AcpAgentSpec {
        id,
        label,
        command: resolve_command(&command, path)?,
        args: fixed,
        env_allow: args.env.clone(),
    }
    .checked()
    .map_err(|error| error.to_string())
}

fn confirm(line: &str, note: Option<&str>, yes: bool) -> Result<(), String> {
    if yes {
        return Ok(());
    }

    let note = note.map(|note| format!("\n{note}")).unwrap_or_default();

    Err(format!(
        "suggested command: {line}{note}\nrun again with --yes to confirm"
    ))
}

/* an absolute path as given, or the first executable on PATH */
pub fn resolve_command(command: &str, path: Option<OsString>) -> Result<PathBuf, String> {
    let given = Path::new(command);

    if given.components().count() > 1 {
        return match given.is_absolute() && is_executable(given) {
            true => Ok(given.to_path_buf()),
            false => Err(format!(
                "{command} is not an absolute path to an executable"
            )),
        };
    }

    let dirs = path.ok_or("PATH is not set; give an absolute --command")?;

    std::env::split_paths(&dirs)
        .map(|dir| dir.join(command))
        .find(|candidate| candidate.is_absolute() && is_executable(candidate))
        .ok_or_else(|| format!("{command} is not on PATH; give an absolute --command"))
}

fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.metadata()
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
#[path = "acp-cli-tests.rs"]
mod tests;
