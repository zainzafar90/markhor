use std::ffi::OsString;
use std::path::{Path, PathBuf};

use clap::{Args, Subcommand};
use markhor_adapter_acp::AcpAgentSpec;
use markhor_contract::acp_agent::AcpAgentId;

use crate::acp::config::{add_agent, load_agents, remove_agent};
use crate::acp::managed::{Pick, home_from_env, plan_managed};
use crate::acp::presets::{PRESET_IDS, preset};
use crate::agent_cli::find::on_path;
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
            let spec = match plan_managed(pick_of(&args), &data_dir, home_from_env()) {
                Some(managed) => managed?,
                None => plan_add(&args, std::env::var_os("PATH"))?,
            };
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

fn pick_of(args: &AcpAddArgs) -> Pick<'_> {
    Pick {
        id: &args.id,
        command: args.command.as_deref(),
        label: args.label.as_deref(),
    }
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

pub fn resolve_command(command: &str, path: Option<OsString>) -> Result<PathBuf, String> {
    let given = Path::new(command);

    if given.components().count() > 1 {
        return match given.is_absolute() {
            true => on_path(given, None),
            false => None,
        }
        .ok_or_else(|| format!("{command} is not an absolute path to an executable"));
    }

    let dirs = path.ok_or("PATH is not set; give an absolute --command")?;

    on_path(given, Some(&dirs))
        .filter(|found| found.is_absolute())
        .ok_or_else(|| format!("{command} is not on PATH; give an absolute --command"))
}

#[cfg(test)]
#[path = "acp-cli-tests.rs"]
mod tests;
