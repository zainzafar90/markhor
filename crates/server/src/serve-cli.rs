use std::net::SocketAddr;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use markhor_adapter_fake::Barriers;
use markhor_contract::harness::Harness;

use crate::access::bind_guard::check_bind;
use crate::access::cors::allowed_origins;
use crate::acp::config::load_agents;
use crate::adapter_select::select_adapters_with;
use crate::admin_cli::AdminCommand;
use crate::agent_cli::config::AgentCliConfig;
use crate::project::paths::WorkspaceRoots;
use crate::run::reconcile::RECONCILE_TIMEOUT;
use crate::server_start::ServerConfig;
use crate::terminal::config::TerminalConfig;

#[derive(Debug, Parser)]
#[command(name = "markhor", version, about = "Markhor server")]
pub struct Cli {
    #[command(subcommand)]
    pub command: CliCommand,
}

#[derive(Debug, Subcommand)]
pub enum CliCommand {
    Serve(ServeArgs),
    #[command(about = "Tunnel to a Markhor server on another machine over ssh")]
    Remote(crate::remote::run::RemoteArgs),
    #[command(flatten)]
    Admin(AdminCommand),
}

#[derive(Debug, Args)]
pub struct ServeArgs {
    #[arg(long, default_value = "127.0.0.1:7420")]
    pub bind: SocketAddr,
    #[arg(long)]
    pub data_dir: Option<PathBuf>,
    #[arg(long)]
    pub web_dir: Option<PathBuf>,
    #[arg(long = "dev-origin")]
    pub dev_origins: Vec<String>,
    #[arg(
        long = "peer-origin",
        help = "Repeatable; another Markhor web app allowed to call this server"
    )]
    pub peer_origins: Vec<String>,
    #[arg(
        long = "harness",
        value_parser = parse_harness,
        help = "Repeatable; the first is the default (claude when absent)"
    )]
    pub harnesses: Vec<Harness>,
    #[arg(long, help = "Allow a non-private --bind; put TLS in front first")]
    pub allow_public_bind: bool,
    #[arg(long, help = "Where new and cloned projects go (default ~/projects)")]
    pub projects_root: Option<PathBuf>,
}

pub fn serve_config(args: ServeArgs) -> Result<ServerConfig, String> {
    check_bind(args.bind, args.allow_public_bind)?;

    let data_dir = resolve_data_dir(args.data_dir)?;

    if let Some(web_dir) = &args.web_dir
        && !web_dir.join("index.html").is_file()
    {
        return Err(format!("--web-dir {} has no index.html", web_dir.display()));
    }

    let dev_origins = allowed_origins(&args.dev_origins, &args.peer_origins)?;
    let acp = load_agents(&data_dir)?;
    let harnesses = enabled_harnesses(args.harnesses, !acp.is_empty());
    let barriers = Barriers::new();
    let adapters = select_adapters_with(&harnesses, barriers.clone(), acp)?;

    Ok(ServerConfig {
        bind: args.bind,
        data_dir,
        web_dir: args.web_dir,
        dev_origins,
        adapters,
        barriers,
        reconcile_timeout: RECONCILE_TIMEOUT,
        roots: workspace_roots(args.projects_root)?,
        terminal: TerminalConfig::from_process(args.allow_public_bind),
        agent_cli: AgentCliConfig::from_process(),
    })
}

/* no agents: acp stays off */
fn enabled_harnesses(chosen: Vec<Harness>, has_acp_agents: bool) -> Vec<Harness> {
    let mut harnesses = match chosen.is_empty() {
        true => vec![Harness::Claude],
        false => chosen,
    };

    if has_acp_agents && !harnesses.contains(&Harness::Acp) {
        harnesses.push(Harness::Acp);
    }

    harnesses
}

fn workspace_roots(projects_root: Option<PathBuf>) -> Result<WorkspaceRoots, String> {
    let home = std::env::var_os("HOME").ok_or_else(|| "HOME is not set".to_owned())?;

    WorkspaceRoots::resolve(&PathBuf::from(home), projects_root.as_deref())
}

pub fn resolve_data_dir(data_dir: Option<PathBuf>) -> Result<PathBuf, String> {
    match data_dir {
        Some(dir) => Ok(dir),
        None => {
            let home = std::env::var_os("HOME")
                .ok_or_else(|| "HOME is not set; pass --data-dir".to_owned())?;

            Ok(PathBuf::from(home).join(".markhor"))
        }
    }
}

fn parse_harness(text: &str) -> Result<Harness, String> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| format!("{text} is not one of claude, codex, opencode, pi, cursor, acp, fake"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn configured_acp_agents_enable_acp_after_the_chosen_harnesses_and_never_twice() {
        assert_eq!(
            enabled_harnesses(Vec::new(), true),
            vec![Harness::Claude, Harness::Acp]
        );

        assert_eq!(
            enabled_harnesses(vec![Harness::Codex], true),
            vec![Harness::Codex, Harness::Acp]
        );

        assert_eq!(
            enabled_harnesses(vec![Harness::Acp, Harness::Codex], true),
            vec![Harness::Acp, Harness::Codex]
        );
    }

    #[test]
    fn no_acp_agents_leaves_the_harness_list_alone() {
        assert_eq!(enabled_harnesses(Vec::new(), false), vec![Harness::Claude]);
    }

    #[test]
    fn harness_cursor_is_a_choice_and_an_unknown_name_lists_it() {
        assert_eq!(parse_harness("cursor"), Ok(Harness::Cursor));
        assert!(parse_harness("gpt").unwrap_err().contains("cursor"));
    }
}
