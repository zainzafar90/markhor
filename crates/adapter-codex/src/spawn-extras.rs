use std::ffi::OsStr;
use std::path::Path;
use std::process::Stdio;

use markhor_contract::agent_home::process_home_env;
use markhor_contract::agent_mcp::{MCP_SERVER_NAME, MCP_TOKEN_ENV, ORIGIN_VAR, TurnSpawn};
use markhor_contract::harness::Harness;
use tokio::process::Command;

const TOOL_TIMEOUT_SECS: u64 = 1_900;

/* token rides in the environment, never argv */
pub fn app_server_argv(base: &[&str], spawn: &TurnSpawn) -> Vec<String> {
    let mut argv: Vec<String> = base.iter().map(|arg| (*arg).to_owned()).collect();

    /* desktop notify hook pops Computer Use prompt */
    argv.extend(["-c".to_owned(), "notify=[]".to_owned()]);

    if let Some(attach) = &spawn.mcp {
        argv.extend([
            "-c".to_owned(),
            format!("mcp_servers.{MCP_SERVER_NAME}.url=\"{}\"", attach.url),
            "-c".to_owned(),
            format!("mcp_servers.{MCP_SERVER_NAME}.bearer_token_env_var=\"{MCP_TOKEN_ENV}\""),
            /* default 60 s cuts 1800 s waits */
            "-c".to_owned(),
            format!("mcp_servers.{MCP_SERVER_NAME}.tool_timeout_sec={TOOL_TIMEOUT_SECS}"),
            /* one leaf keeps user policy; set beats snapshots */
            "-c".to_owned(),
            format!("shell_environment_policy.set.{MCP_TOKEN_ENV}=\"\""),
            /* snapshots must not receive the token (0.146) */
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

    if let Some((var, value)) = process_home_env(Harness::Codex, spawn.config_dir.as_deref()) {
        command.env(var, value);
    }

    if let Some(attach) = &spawn.mcp {
        command.env(MCP_TOKEN_ENV, attach.token.reveal());
    }

    command
}

#[cfg(test)]
#[path = "spawn-extras-tests.rs"]
mod tests;
