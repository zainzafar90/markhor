use std::path::Path;

use tokio::process::Command;

use crate::checkpoint::git::{Deadline, GitOut};
use crate::git::command::{Tool, ToolError, command, kill_group};

pub fn isolated(cwd: &Path, args: &[&str]) -> Command {
    let mut git = command(Tool::Git, cwd, args);

    for (name, _) in std::env::vars_os() {
        if name.as_encoded_bytes().starts_with(b"GIT_") {
            git.env_remove(name);
        }
    }

    git.env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_OPTIONAL_LOCKS", "0");

    git
}

pub async fn discover(cwd: &Path, args: &[&str], deadline: Deadline) -> Result<GitOut, ToolError> {
    let child = isolated(cwd, args)
        .spawn()
        .map_err(|error| ToolError::Failed(format!("git discovery: {error}")))?;
    let group = child.id();

    match tokio::time::timeout(deadline.left("git discovery")?, child.wait_with_output()).await {
        Err(_) => {
            kill_group(group);

            Err(ToolError::Timeout("git discovery".to_owned()))
        }
        Ok(Err(error)) => Err(ToolError::Failed(format!("git discovery: {error}"))),
        Ok(Ok(output)) => Ok(GitOut {
            success: output.status.success(),
            stdout: output.stdout,
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        }),
    }
}
