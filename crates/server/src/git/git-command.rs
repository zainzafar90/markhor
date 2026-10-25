use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::process::{Child, Command};
use zenro_contract::reply::ErrorCode;

use crate::git::redact::redact;
use crate::op_error::OpError;

pub const READ_STEP: Duration = Duration::from_secs(10);
pub const FETCH_STEP: Duration = Duration::from_secs(10);
pub const PUBLISH_STEP: Duration = Duration::from_secs(120);
pub const CLONE_STEP: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Git,
    Gh,
}

impl Tool {
    fn program(self) -> &'static str {
        match self {
            Self::Git => "git",
            Self::Gh => "gh",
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
            ToolError::Missing(Tool::Gh) => ErrorCode::GhMissing,
            ToolError::Missing(Tool::Git) | ToolError::Failed(_) => ErrorCode::GitFailed,
            ToolError::Timeout(_) => ErrorCode::GitTimeout,
        };

        OpError::rejected(code, error.to_string())
    }
}

/* never a shell; prompts off so nothing hangs */
pub fn command(tool: Tool, dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(tool.program());

    command
        .args(args)
        .current_dir(dir)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GH_PROMPT_DISABLED", "1")
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .kill_on_drop(true);

    command
}

pub fn spawn(tool: Tool, dir: &Path, args: &[&str]) -> Result<Child, ToolError> {
    if !dir.is_dir() {
        return Err(ToolError::Failed(format!(
            "{} has no folder {} to run in",
            tool.program(),
            dir.display()
        )));
    }

    command(tool, dir, args).spawn().map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            return ToolError::Missing(tool);
        }

        ToolError::Failed(format!("cannot start {}: {error}", tool.program()))
    })
}

/* output even on a nonzero exit; callers decide */
pub async fn run(
    tool: Tool,
    dir: &Path,
    args: &[&str],
    timeout: Duration,
) -> Result<ToolOutput, ToolError> {
    let child = spawn(tool, dir, args)?;
    let group = child.id();
    let label = describe(tool, args);

    match tokio::time::timeout(timeout, child.wait_with_output()).await {
        Err(_) => {
            kill_group(group);

            Err(ToolError::Timeout(label))
        }
        Ok(Err(error)) => Err(ToolError::Failed(format!("{label}: {error}"))),
        Ok(Ok(output)) => Ok(ToolOutput {
            success: output.status.success(),
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: redact(String::from_utf8_lossy(&output.stderr).trim()),
        }),
    }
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

fn describe(tool: Tool, args: &[&str]) -> String {
    let verb = args
        .iter()
        .find(|arg| !arg.starts_with('-'))
        .copied()
        .unwrap_or("");

    format!("{} {verb}", tool.program())
}
