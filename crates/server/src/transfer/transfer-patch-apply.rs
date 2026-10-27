use std::path::Path;
use std::process::Stdio;

use tokio::io::AsyncWriteExt;
use zenro_contract::transfer_steps::MAX_PATCH_FILES;

use crate::git::command::{PUBLISH_STEP, Tool, command, spawn_command};
use crate::git::redact::redact;
use crate::git::wait::wait_bounded;
use crate::op_error::OpError;
use crate::transfer::patch_check::{refused, scan_patch};

/* a repo of its own: no config, no filters, no hooks, whatever the target has */
fn isolated(worktree: &Path, git_dir: &Path, args: &[&str]) -> tokio::process::Command {
    let mut git = command(Tool::Git, worktree, args);

    git.env("GIT_DIR", git_dir)
        .env("GIT_WORK_TREE", worktree)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("GIT_CONFIG_PARAMETERS")
        .env_remove("GIT_CONFIG_COUNT")
        .stdin(Stdio::piped());

    git
}

struct Done {
    success: bool,
    stdout: Vec<u8>,
    stderr: String,
}

/* git reads only these bytes, never a path the sender can still write */
async fn run_on(command: tokio::process::Command, input: &[u8]) -> Result<Done, OpError> {
    let mut child = spawn_command(Tool::Git, command)?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| OpError::Persistence("git stdin is not open".to_owned()))?;
    let bytes = input.to_vec();
    let writer = tokio::spawn(async move { stdin.write_all(&bytes).await });
    let output = wait_bounded(child, PUBLISH_STEP, "git apply").await?;

    /* git may stop reading early when it rejects the patch */
    let _ = writer.await;

    Ok(Done {
        success: output.status.success(),
        stdout: output.stdout,
        stderr: redact(String::from_utf8_lossy(&output.stderr).trim()),
    })
}

async fn clean_git_dir(scratch: &Path) -> Result<(), OpError> {
    tokio::fs::create_dir_all(scratch)
        .await
        .map_err(|error| OpError::Persistence(format!("apply folder: {error}")))?;

    let mut init = command(
        Tool::Git,
        scratch,
        &["init", "--bare", "-q", "--template=", "."],
    );

    init.env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .stdin(Stdio::piped());

    match run_on(init, b"").await?.success {
        true => Ok(()),
        false => Err(OpError::Persistence(
            "cannot prepare the apply folder".to_owned(),
        )),
    }
}

fn rejected(done: &Done, what: &str) -> OpError {
    refused(&format!("{what}: {}", done.stderr))
}

/* git's own count of the files it would touch */
async fn count_files(worktree: &Path, git_dir: &Path, patch: &[u8]) -> Result<u64, OpError> {
    let args = ["apply", "--numstat", "-z", "-"];
    let done = run_on(isolated(worktree, git_dir, &args), patch).await?;

    if !done.success {
        return Err(rejected(
            &done,
            "The uncommitted changes are not a valid patch",
        ));
    }

    Ok(String::from_utf8_lossy(&done.stdout)
        .split('\0')
        .filter(|entry| entry.splitn(3, '\t').count() == 3)
        .count() as u64)
}

/* all or nothing: scanned, counted and applied from the same bytes */
pub async fn apply_sealed(worktree: &Path, scratch: &Path, patch: Vec<u8>) -> Result<(), OpError> {
    scan_patch(&patch)?;
    clean_git_dir(scratch).await?;

    if count_files(worktree, scratch, &patch).await? > MAX_PATCH_FILES {
        return Err(refused("The uncommitted changes touch too many files"));
    }

    let args = ["apply", "--binary", "--whitespace=nowarn", "-"];
    let done = run_on(isolated(worktree, scratch, &args), &patch).await?;

    match done.success {
        true => Ok(()),
        false => Err(rejected(
            &done,
            "The uncommitted changes do not apply there",
        )),
    }
}

#[cfg(test)]
#[path = "transfer-patch-apply-tests.rs"]
mod tests;
