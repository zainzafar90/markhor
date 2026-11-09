use std::path::Path;
use std::time::Duration;

use markhor_contract::transfer_steps::MAX_PATCH_FILES;
use tokio::process::Command;

use crate::git::command::{Tool, ToolError, command, run_command};
use crate::git::redact::redact;
use crate::op_error::OpError;
use crate::transfer::patch_diff::{Diffed, diff_into};

pub const STEP: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Patch {
    Built { bytes: u64, files: u64 },
    TooBig,
    LfsPointers,
}

/* throwaway index leaves folder's index and objects untouched */
pub fn on_index(dir: &Path, index: &Path, args: &[&str]) -> Command {
    let mut git = command(Tool::Git, dir, args);

    git.env("GIT_INDEX_FILE", index)
        .env("GIT_LITERAL_PATHSPECS", "1");

    git
}

async fn output(git: Command, label: &str) -> Result<Vec<u8>, OpError> {
    let done = run_command(Tool::Git, git, label, STEP).await?;

    if !done.status.success() {
        return Err(ToolError::Failed(format!(
            "{label} failed: {}",
            redact(String::from_utf8_lossy(&done.stderr).trim())
        ))
        .into());
    }

    Ok(done.stdout)
}

/* untracked, non-ignored paths join as intent-to-add entries */
/* git -z output: NUL ends each path */
fn count_nul_paths(output: &[u8]) -> u64 {
    output
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .count() as u64
}

async fn track_untracked(dir: &Path, index: &Path, list: &Path) -> Result<Option<u64>, OpError> {
    let others = output(
        on_index(
            dir,
            index,
            &["ls-files", "--others", "--exclude-standard", "-z"],
        ),
        "git ls-files",
    )
    .await?;
    let count = count_nul_paths(&others);

    if count > MAX_PATCH_FILES {
        return Ok(None);
    }

    if count > 0 {
        tokio::fs::write(list, &others)
            .await
            .map_err(|error| OpError::Persistence(format!("patch scratch: {error}")))?;

        let from = format!("--pathspec-from-file={}", list.display());

        output(
            on_index(dir, index, &["add", "-N", &from, "--pathspec-file-nul"]),
            "git add",
        )
        .await?;
    }

    Ok(Some(count))
}

/* binary patch of uncommitted changes into `out`; read-only */
pub async fn build_patch(dir: &Path, scratch: &Path, out: &Path) -> Result<Patch, OpError> {
    let index = scratch.join("patch-index");
    let list = scratch.join("patch-paths");

    tokio::fs::create_dir_all(scratch)
        .await
        .map_err(|error| OpError::Persistence(format!("patch scratch: {error}")))?;
    output(
        on_index(dir, &index, &["read-tree", "HEAD"]),
        "git read-tree",
    )
    .await?;

    let diffed = match track_untracked(dir, &index, &list).await? {
        None => Diffed::TooBig,
        Some(_) => diff_into(dir, &index, out).await?,
    };
    let bytes = match diffed {
        Diffed::Bytes(bytes) => bytes,
        Diffed::TooBig => return Ok(Patch::TooBig),
        Diffed::LfsPointers => return Ok(Patch::LfsPointers),
    };
    let names = output(
        on_index(dir, &index, &["diff", "--name-only", "-z", "HEAD"]),
        "git diff",
    )
    .await?;
    let files = count_nul_paths(&names);

    Ok(match files > MAX_PATCH_FILES {
        true => Patch::TooBig,
        false => Patch::Built { bytes, files },
    })
}

/* missing scratch is already clean */
pub async fn clear_scratch(scratch: &Path) -> Result<(), OpError> {
    match tokio::fs::remove_dir_all(scratch).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(OpError::Persistence(format!("patch scratch: {error}"))),
    }
}

#[cfg(test)]
#[path = "transfer-patch-tests.rs"]
mod tests;
