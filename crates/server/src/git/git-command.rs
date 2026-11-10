use std::path::Path;
use std::process::{Output, Stdio};
use std::time::Duration;

use markhor_contract::reply::ErrorCode;
use tokio::process::{Child, Command};

use crate::git::gh_host_config::ensure_host;
use crate::git::redact::redact;
use crate::git::wait::wait_bounded;
use crate::op_error::OpError;
use crate::process::group_run::group_command;

pub const READ_STEP: Duration = Duration::from_secs(10);
pub const FETCH_STEP: Duration = Duration::from_secs(10);
pub const PUBLISH_STEP: Duration = Duration::from_secs(120);
pub const CLONE_STEP: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Git,
    Gh,
    Glab,
}

impl Tool {
    fn program(self) -> &'static str {
        match self {
            Self::Git => "git",
            Self::Gh => "gh",
            Self::Glab => "glab",
        }
    }
}

#[derive(Debug)]
pub struct ToolOutput {
    pub success: bool,
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ToolError {
    #[error("{} is not installed on this server", .0.program())]
    Missing(Tool),
    #[error("{0} timed out; outcome unknown")]
    Timeout(String),
    #[error("{0}")]
    Failed(String),
}

impl From<ToolError> for OpError {
    fn from(error: ToolError) -> Self {
        let code = match &error {
            ToolError::Missing(Tool::Gh | Tool::Glab) => ErrorCode::GhMissing,
            ToolError::Missing(Tool::Git) | ToolError::Failed(_) => ErrorCode::GitFailed,
            ToolError::Timeout(_) => ErrorCode::GitTimeout,
        };

        OpError::rejected(code, error.to_string())
    }
}

/* never a shell; prompts off so nothing hangs */
pub fn command(tool: Tool, dir: &Path, args: &[&str]) -> Command {
    let mut command = group_command(tool.program());

    command
        .args(args)
        .current_dir(dir)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GH_PROMPT_DISABLED", "1")
        .env("NO_PROMPT", "1")
        /* ssh fails fast, never prompts on tty */
        .env("SSH_ASKPASS", "false")
        .env("SSH_ASKPASS_REQUIRE", "force")
        /* flags name the repo, never the environment */
        .env_remove("GH_REPO")
        .env_remove("GH_HOST")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    crate::git::gh_host::with_host(tool, dir, command)
}

pub fn spawn(tool: Tool, dir: &Path, args: &[&str]) -> Result<Child, ToolError> {
    spawn_in(tool, dir, command(tool, dir, args))
}

pub fn spawn_in(tool: Tool, dir: &Path, command: Command) -> Result<Child, ToolError> {
    if !dir.is_dir() {
        return Err(ToolError::Failed(format!(
            "{} has no folder {} to run in",
            tool.program(),
            dir.display()
        )));
    }

    spawn_command(tool, command)
}

pub fn spawn_command(tool: Tool, mut command: Command) -> Result<Child, ToolError> {
    command.spawn().map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            return ToolError::Missing(tool);
        }

        ToolError::Failed(format!("cannot start {}: {error}", tool.program()))
    })
}

/* raw output: stdout need not be UTF-8 */
pub async fn run_command(
    tool: Tool,
    command: Command,
    label: &str,
    timeout: Duration,
) -> Result<Output, ToolError> {
    wait_bounded(spawn_command(tool, command)?, timeout, label).await
}

/* output even on a nonzero exit; callers decide */
pub async fn run(
    tool: Tool,
    dir: &Path,
    args: &[&str],
    timeout: Duration,
) -> Result<ToolOutput, ToolError> {
    ensure_host(tool, dir).await?;

    run_pinless(tool, dir, args, timeout).await
}

/* host discovery itself must not discover */
pub async fn run_pinless(
    tool: Tool,
    dir: &Path,
    args: &[&str],
    timeout: Duration,
) -> Result<ToolOutput, ToolError> {
    let child = spawn(tool, dir, args)?;
    let output = wait_bounded(child, timeout, &describe(tool, args)).await?;

    Ok(ToolOutput {
        success: output.status.success(),
        code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: redact(String::from_utf8_lossy(&output.stderr).trim()),
    })
}

/* trimmed stdout, or Failed with the redacted stderr */
pub async fn run_ok(
    tool: Tool,
    dir: &Path,
    args: &[&str],
    timeout: Duration,
) -> Result<String, ToolError> {
    let output = run(tool, dir, args, timeout).await?;

    if !output.success {
        return Err(failure(tool, args, &output));
    }

    Ok(output.stdout.trim().to_owned())
}

pub fn failure(tool: Tool, args: &[&str], output: &ToolOutput) -> ToolError {
    ToolError::Failed(format!(
        "{} failed: {}",
        describe(tool, args),
        output.stderr
    ))
}

pub fn kill_group(group: Option<u32>) {
    let Some(group) = group.and_then(|id| i32::try_from(id).ok()) else {
        return;
    };

    /* SAFETY: signals only the group we spawned */
    unsafe {
        libc::kill(-group, libc::SIGKILL);
    }
}

pub fn verb_of<'a>(args: &[&'a str]) -> &'a str {
    args.iter()
        .find(|arg| !arg.starts_with('-'))
        .copied()
        .unwrap_or("")
}

fn describe(tool: Tool, args: &[&str]) -> String {
    format!("{} {}", tool.program(), verb_of(args))
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::*;

    #[test]
    fn ssh_prompts_go_to_a_failing_askpass_not_the_tty() {
        let built = command(Tool::Git, Path::new("."), &["fetch"]);
        let env: Vec<_> = built.as_std().get_envs().collect();

        assert!(env.contains(&(OsStr::new("SSH_ASKPASS_REQUIRE"), Some(OsStr::new("force")))));
        assert!(env.contains(&(OsStr::new("SSH_ASKPASS"), Some(OsStr::new("false")))));
    }
}
