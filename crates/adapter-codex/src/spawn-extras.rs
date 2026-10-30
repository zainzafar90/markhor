use std::ffi::OsStr;
use std::path::Path;
use std::process::Stdio;

use markhor_contract::account::config_env_var;
use markhor_contract::agent_mcp::{MCP_SERVER_NAME, MCP_TOKEN_ENV, ORIGIN_VAR, TurnSpawn};
use markhor_contract::harness::Harness;
use tokio::process::Command;

const TOOL_TIMEOUT_SECS: u64 = 1_900;

/* the token rides in the environment, named here, never in argv */
pub fn app_server_argv(base: &[&str], spawn: &TurnSpawn) -> Vec<String> {
    let mut argv: Vec<String> = base.iter().map(|arg| (*arg).to_owned()).collect();

    if let Some(attach) = &spawn.mcp {
        argv.extend([
            "-c".to_owned(),
            format!("mcp_servers.{MCP_SERVER_NAME}.url=\"{}\"", attach.url),
            "-c".to_owned(),
            format!("mcp_servers.{MCP_SERVER_NAME}.bearer_token_env_var=\"{MCP_TOKEN_ENV}\""),
            /* default 60 s cuts a wait the server allows 1800 s */
            "-c".to_owned(),
            format!("mcp_servers.{MCP_SERVER_NAME}.tool_timeout_sec={TOOL_TIMEOUT_SECS}"),
            /* one leaf keeps the user's policy; set also beats a snapshot */
            "-c".to_owned(),
            format!("shell_environment_policy.set.{MCP_TOKEN_ENV}=\"\""),
            /* 0.146 snapshots inherited exports to a file; the token must not reach it */
            "-c".to_owned(),
            "features.shell_snapshot=false".to_owned(),
        ]);
    }

    argv
}

/* own group, so the whole tree dies */
pub fn app_server_command<S: AsRef<OsStr>>(
    binary: &Path,
    cwd: &str,
    argv: &[S],
    spawn: &TurnSpawn,
) -> Command {
    let mut command = Command::new(binary);

    command
        .args(argv)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .kill_on_drop(true);

    if let Some(origin) = &spawn.origin {
        command.env(ORIGIN_VAR, origin);
    }

    if let (Some(dir), Some(var)) = (&spawn.config_dir, config_env_var(Harness::Codex)) {
        command.env(var, dir);
    }

    if let Some(attach) = &spawn.mcp {
        command.env(MCP_TOKEN_ENV, attach.token.reveal());
    }

    command
}

#[cfg(test)]
#[path = "spawn-extras-tests.rs"]
mod tests;
