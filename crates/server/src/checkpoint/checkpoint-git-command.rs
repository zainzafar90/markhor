use std::path::Path;

use tokio::process::Command;

use crate::checkpoint::git::{Deadline, GitOut};
use crate::git::command::{Tool, ToolError, command};
use crate::git::wait::wait_bounded;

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
    let left = deadline.left("git discovery")?;
    let output = wait_bounded(child, left, "git discovery").await?;

    Ok(GitOut {
        success: output.status.success(),
        stdout: output.stdout,
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    })
}
