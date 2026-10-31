use std::path::Path;

use markhor_contract::reply::ErrorCode;

use crate::git::command::{PUBLISH_STEP, Tool, run_ok};
use crate::op_error::OpError;

pub async fn has_ignored_files(folder: &Path) -> Result<bool, OpError> {
    let ignored = run_ok(
        Tool::Git,
        folder,
        &[
            "ls-files",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
            "-z",
        ],
        PUBLISH_STEP,
    )
    .await?;

    Ok(!ignored.is_empty())
}

pub async fn require_no_ignored_files(folder: &Path) -> Result<(), OpError> {
    if !has_ignored_files(folder).await? {
        return Ok(());
    }

    Err(OpError::rejected(
        ErrorCode::FileConflict,
        "ignored files remain in the worktree; preserve them elsewhere before removing this folder",
    ))
}
