use std::ffi::OsStr;
use std::path::Path;
use std::process::Stdio;

use markhor_contract::account::config_env_var;
use markhor_contract::agent_mcp::{ORIGIN_VAR, TurnSpawn};
use markhor_contract::harness::Harness;
use tokio::process::Command;

pub fn app_server_argv(base: &[&str]) -> Vec<String> {
    let mut argv: Vec<String> = base.iter().map(|arg| (*arg).to_owned()).collect();

    /* desktop notify hook pops Computer Use prompt */
    argv.extend(["-c".to_owned(), "notify=[]".to_owned()]);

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

    command
}

#[cfg(test)]
#[path = "spawn-extras-tests.rs"]
mod tests;
