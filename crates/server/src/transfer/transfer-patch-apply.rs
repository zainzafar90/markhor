use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use markhor_contract::transfer_steps::MAX_PATCH_FILES;
use tokio::io::AsyncWriteExt;

use crate::git::command::{PUBLISH_STEP, Tool, command, spawn_command};
use crate::git::redact::redact;
use crate::git::wait::wait_bounded;
use crate::op_error::OpError;
use crate::transfer::patch_check::scan_patch;
use crate::transfer::patch_marker::{begin_apply, interrupted};
use crate::transfer::patch_sections::split_sections;
use crate::transfer::patch_targets::check_targets;
use crate::transfer::refusal::refused;

/* isolated repo: no target config, filters, hooks */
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

/* git reads these bytes, never a sender-writable path */
async fn run_on(command: tokio::process::Command, input: &[u8]) -> Result<Done, OpError> {
    let mut child = spawn_command(Tool::Git, command)?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| OpError::Persistence("git stdin is not open".to_owned()))?;
    let bytes = input.to_vec();
    let writer = tokio::spawn(async move { stdin.write_all(&bytes).await });
    let output = wait_bounded(child, PUBLISH_STEP, "git apply").await?;

    /* git may stop reading early when it rejects */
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

async fn touched(worktree: &Path, git_dir: &Path, patch: &[u8]) -> Result<Vec<PathBuf>, OpError> {
    let args = ["apply", "--numstat", "-z", "-"];
    let done = run_on(isolated(worktree, git_dir, &args), patch).await?;

    if !done.success {
        return Err(rejected(
            &done,
            "The uncommitted changes are not a valid patch",
        ));
    }

    Ok(done
        .stdout
        .split(|byte| *byte == 0)
        .filter_map(|entry| entry.splitn(3, |byte| *byte == b'\t').nth(2))
        .map(|bytes| PathBuf::from(std::ffi::OsString::from_vec(bytes.to_vec())))
        .collect())
}

/* all or nothing; scan, count, apply same bytes */
pub async fn apply_sealed(
    worktree: &Path,
    scratch: &Path,
    patch: Vec<u8>,
    marker: &Path,
) -> Result<(), OpError> {
    if tokio::fs::try_exists(marker)
        .await
        .map_err(|error| OpError::Persistence(format!("apply marker: {error}")))?
    {
        return Err(interrupted());
    }

    let literals = scan_patch(&patch)?;

    clean_git_dir(scratch).await?;

    let paths = touched(worktree, scratch, &patch).await?;

    if paths.len() as u64 > MAX_PATCH_FILES {
        return Err(refused("The uncommitted changes touch too many files"));
    }

    check_targets(worktree, &paths, literals + patch.len() as u64)?;

    begin_apply(marker).await?;

    let (staged, unstaged) = split_sections(&patch);
    let mut wrote = false;

    if let Some(staged) = staged {
        write_files(worktree, scratch, staged, marker, wrote).await?;
        wrote = true;
        stage_index(worktree, staged).await?;
    }

    match unstaged.is_empty() {
        true => Ok(()),
        false => write_files(worktree, scratch, unstaged, marker, wrote).await,
    }
}

/* only a first refused apply is clean */
async fn write_files(
    worktree: &Path,
    scratch: &Path,
    patch: &[u8],
    marker: &Path,
    wrote: bool,
) -> Result<(), OpError> {
    let args = ["apply", "--binary", "--whitespace=nowarn", "-"];
    let done = run_on(isolated(worktree, scratch, &args), patch).await?;

    if done.success {
        return Ok(());
    }

    if !wrote {
        tokio::fs::remove_file(marker)
            .await
            .map_err(|error| OpError::Persistence(format!("apply marker: {error}")))?;
    }

    Err(rejected(
        &done,
        "The uncommitted changes do not apply there",
    ))
}

/* staged part also enters the index */
async fn stage_index(worktree: &Path, patch: &[u8]) -> Result<(), OpError> {
    let args = ["apply", "--cached", "--binary", "--whitespace=nowarn", "-"];
    let mut git = command(Tool::Git, worktree, &args);

    git.stdin(Stdio::piped());

    let done = run_on(git, patch).await?;

    match done.success {
        true => Ok(()),
        false => Err(rejected(&done, "The staged changes do not apply there")),
    }
}

#[cfg(test)]
#[path = "transfer-patch-apply-marker-tests.rs"]
mod marker_tests;
#[cfg(test)]
#[path = "transfer-patch-apply-tests.rs"]
mod tests;
