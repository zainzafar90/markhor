use std::path::Path;
use std::process::Stdio;

use super::{Tool, command, rejected, run_on, write_files};
use crate::op_error::OpError;

/* staged part also enters the index */
pub(super) async fn stage_index(
    worktree: &Path,
    patch: &[u8],
    extra: &[&str],
) -> Result<(), OpError> {
    let mut args = vec!["apply", "--cached", "--binary", "--whitespace=nowarn"];

    args.extend(extra);
    args.push("-");

    let mut git = command(Tool::Git, worktree, &args);

    git.stdin(Stdio::piped());

    let done = run_on(git, patch).await?;

    match done.success {
        true => Ok(()),
        false => Err(rejected(&done, "The staged changes do not apply there")),
    }
}

/* failed move leaves the target as before */
pub(super) async fn undo(
    worktree: &Path,
    scratch: &Path,
    staged: &[u8],
    marker: &Path,
    cause: OpError,
) -> Result<(), OpError> {
    if !staged.is_empty() {
        let back = ["--reverse"];

        stage_index(worktree, staged, &back).await?;
        write_files(worktree, scratch, staged, &back).await?;
    }

    tokio::fs::remove_file(marker)
        .await
        .map_err(|error| OpError::Persistence(format!("apply marker: {error}")))?;

    Err(cause)
}

/* a refusal wrote nothing; other errors are unknown */
pub(super) async fn clear_if_rejected(marker: &Path, cause: OpError) -> Result<(), OpError> {
    if matches!(cause, OpError::Rejected { .. }) {
        remove_marker(marker).await?;
    }

    Err(cause)
}

async fn remove_marker(marker: &Path) -> Result<(), OpError> {
    tokio::fs::remove_file(marker)
        .await
        .map_err(|error| OpError::Persistence(format!("apply marker: {error}")))
}
