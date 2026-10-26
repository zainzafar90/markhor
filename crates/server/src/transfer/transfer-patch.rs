use std::path::Path;
use std::time::Duration;

use tokio::process::Command;
use zenro_contract::transfer_steps::MAX_PATCH_FILES;

use crate::git::command::{Tool, ToolError, command};
use crate::git::wait::wait_bounded;
use crate::op_error::OpError;
use crate::transfer::patch_diff::diff_into;

pub const STEP: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Patch {
    Built { bytes: u64, files: u64 },
    TooBig,
}

/* a throwaway index keeps the folder's own index and objects untouched */
pub fn on_index(dir: &Path, index: &Path, args: &[&str]) -> Command {
    let mut git = command(Tool::Git, dir, args);

    git.env("GIT_INDEX_FILE", index)
        .env("GIT_LITERAL_PATHSPECS", "1");

    git
}

async fn output(git: Command, label: &str) -> Result<Vec<u8>, OpError> {
    let mut git = git;
    let child = git
        .spawn()
        .map_err(|error| OpError::Persistence(format!("cannot start git: {error}")))?;
    let done = wait_bounded(child, STEP, label).await?;

    if !done.status.success() {
        return Err(ToolError::Failed(format!(
            "{label} failed: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        ))
        .into());
    }

    Ok(done.stdout)
}

/* untracked, non-ignored paths join as intent-to-add entries */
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
    let count = others
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .count() as u64;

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

/* binary patch of every uncommitted change, written to `out`; reads only */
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

    let built = match track_untracked(dir, &index, &list).await? {
        None => None,
        Some(_) => diff_into(dir, &index, out).await?,
    };
    let Some(bytes) = built else {
        return Ok(Patch::TooBig);
    };
    let names = output(
        on_index(dir, &index, &["diff", "--name-only", "-z", "HEAD"]),
        "git diff",
    )
    .await?;
    let files = names
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
        .count() as u64;

    Ok(match files > MAX_PATCH_FILES {
        true => Patch::TooBig,
        false => Patch::Built { bytes, files },
    })
}

/* clears the scratch files; a missing one is already clean */
pub async fn clear_scratch(scratch: &Path) -> Result<(), OpError> {
    match tokio::fs::remove_dir_all(scratch).await {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(OpError::Persistence(format!("patch scratch: {error}"))),
    }
}
