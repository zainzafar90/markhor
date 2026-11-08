use std::process::Stdio;

use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_mcp::ORIGIN_VAR;
use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};

use crate::acp_process::ProcessGroup;
use crate::acp_spec::{AcpAgentSpec, BASE_ENV};

pub struct Pipes {
    pub stdin: ChildStdin,
    pub stdout: ChildStdout,
    pub stderr: ChildStderr,
}

pub fn agent_command(
    spec: &AcpAgentSpec,
    cwd: &str,
    origin: Option<&str>,
    lookup: impl Fn(&str) -> Option<std::ffi::OsString>,
) -> Command {
    let mut command = Command::new(&spec.command);

    command
        .args(&spec.args)
        .current_dir(cwd)
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);

    let named = BASE_ENV
        .iter()
        .copied()
        .chain(spec.env_allow.iter().map(String::as_str));

    for name in named {
        if let Some(value) = lookup(name) {
            command.env(name, value);
        }
    }

    if let Some(origin) = origin {
        command.env(ORIGIN_VAR, origin);
    }

    command
}

pub fn spawn_agent(
    spec: &AcpAgentSpec,
    cwd: &str,
    origin: Option<&str>,
) -> Result<(ProcessGroup, Pipes), AdapterError> {
    spawn_agent_with(spec, cwd, origin, &[])
}

pub fn spawn_agent_with(
    spec: &AcpAgentSpec,
    cwd: &str,
    origin: Option<&str>,
    extra_env: &[(&str, &str)],
) -> Result<(ProcessGroup, Pipes), AdapterError> {
    if !is_executable(&spec.command) {
        return Err(AdapterError::BinaryNotFound(
            spec.command.display().to_string(),
        ));
    }

    let mut command = agent_command(spec, cwd, origin, |name| std::env::var_os(name));

    command.envs(extra_env.iter().copied());

    let mut child = command
        .spawn()
        .map_err(|error| AdapterError::Spawn(format!("{}: {error}", spec.command.display())))?;
    let pipes = match (child.stdin.take(), child.stdout.take(), child.stderr.take()) {
        (Some(stdin), Some(stdout), Some(stderr)) => Pipes {
            stdin,
            stdout,
            stderr,
        },
        _ => return Err(kill_unowned(child, "agent pipes unavailable")),
    };
    let Some(id) = child.id().and_then(|pid| libc::pid_t::try_from(pid).ok()) else {
        return Err(kill_unowned(child, "agent has no usable pid"));
    };

    Ok((ProcessGroup::new(child, id), pipes))
}

fn kill_unowned(mut child: Child, reason: &str) -> AdapterError {
    if let Err(error) = child.start_kill() {
        tracing::warn!(%error, "could not kill an agent we cannot own");
    }

    AdapterError::Spawn(reason.to_owned())
}

fn is_executable(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.metadata()
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(test)]
#[path = "acp-launch-tests.rs"]
mod tests;
