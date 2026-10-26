use std::path::Path;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use zenro_contract::transfer_steps::{MAX_PATCH_BYTES, MAX_PATCH_FILES};

use crate::git::command::{Tool, ToolError, command, kill_group};
use crate::git::wait::wait_bounded;
use crate::op_error::OpError;

const STEP: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Patch {
    Built { bytes: u64, files: u64 },
    TooBig,
}

/* a throwaway index keeps the folder's own index and objects untouched */
fn on_index(dir: &Path, index: &Path, args: &[&str]) -> Command {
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
        on_index(dir, index, &["ls-files", "--others", "--exclude-standard", "-z"]),
        "git ls-files",
    )
    .await?;
    let count = others.split(|byte| *byte == 0).filter(|path| !path.is_empty()).count() as u64;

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

/* stops reading past the cap and kills git, so a huge diff never lands */
async fn diff_into(dir: &Path, index: &Path, out: &Path) -> Result<Option<u64>, OpError> {
    let args = ["diff", "--binary", "--no-renames", "--no-ext-diff", "--no-textconv", "HEAD"];
    let mut child = on_index(dir, index, &args)
        .spawn()
        .map_err(|error| OpError::Persistence(format!("cannot start git: {error}")))?;
    let group = child.id();
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| OpError::Persistence("git diff has no output pipe".to_owned()))?;
    let mut file = tokio::fs::File::create(out)
        .await
        .map_err(|error| OpError::Persistence(format!("patch file: {error}")))?;
    let mut chunk = vec![0_u8; 64 * 1024];
    let mut bytes = 0_u64;

    let copied = tokio::time::timeout(STEP, async {
        loop {
            let read = stdout
                .read(&mut chunk)
                .await
                .map_err(|error| OpError::Persistence(format!("git diff output: {error}")))?;

            if read == 0 {
                return Ok::<Option<u64>, OpError>(Some(bytes));
            }

            bytes += read as u64;

            if bytes > MAX_PATCH_BYTES {
                return Ok(None);
            }

            file.write_all(&chunk[..read])
                .await
                .map_err(|error| OpError::Persistence(format!("patch file: {error}")))?;
        }
    })
    .await;

    let outcome = match copied {
        Ok(done) => done?,
        Err(_) => {
            kill_group(group);

            return Err(ToolError::Timeout("git diff".to_owned()).into());
        }
    };

    if outcome.is_none() {
        kill_group(group);
    }

    file.flush()
        .await
        .map_err(|error| OpError::Persistence(format!("patch file: {error}")))?;

    let done = wait_bounded(child, STEP, "git diff").await?;

    if outcome.is_some() && !done.status.success() {
        return Err(ToolError::Failed(format!(
            "git diff failed: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        ))
        .into());
    }

    Ok(outcome)
}

/* binary patch of every uncommitted change, written to `out`; reads only */
pub async fn build_patch(dir: &Path, scratch: &Path, out: &Path) -> Result<Patch, OpError> {
    let index = scratch.join("patch-index");
    let list = scratch.join("patch-paths");

    tokio::fs::create_dir_all(scratch)
        .await
        .map_err(|error| OpError::Persistence(format!("patch scratch: {error}")))?;
    output(on_index(dir, &index, &["read-tree", "HEAD"]), "git read-tree").await?;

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
    let files = names.split(|byte| *byte == 0).filter(|name| !name.is_empty()).count() as u64;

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
