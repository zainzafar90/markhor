/* ported from T3 Code (MIT): apps/server/src/vcs/GitVcsDriver.ts */
use std::path::Path;

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::git_command::{discover, isolated};
use crate::checkpoint::locate::Located;
use crate::checkpoint::snapshot::CaptureFail;
use crate::git::wait::wait_bounded;

/* checkout's index not borrowable; start from HEAD */
pub async fn reseed(
    env: &GitEnv,
    index: &Path,
    at: &Located,
    deadline: Deadline,
) -> Result<(), CaptureFail> {
    std::fs::remove_file(index)
        .map_err(|error| CaptureFail::Failed(format!("index reset: {error}")))?;

    let Some(head) = at.head.as_deref() else {
        env.ok(&["read-tree", "--empty"], None, deadline).await?;

        return Ok(());
    };

    if config_true(at, "core.sparseCheckout", deadline).await? {
        /* a rebuild would drop exclusions, faking deletions */
        if !config_true(at, "core.sparseCheckoutCone", deadline).await? {
            return Err(CaptureFail::Failed(
                "cannot rebuild a checkpoint index for a non-cone sparse checkout".to_owned(),
            ));
        }

        return read_sparse(index, at, head, deadline).await;
    }

    env.ok(&["read-tree", head], None, deadline).await?;

    Ok(())
}

async fn config_true(at: &Located, key: &str, deadline: Deadline) -> Result<bool, CaptureFail> {
    let args = ["config", "--bool", key];
    let read = discover(&at.toplevel, &args, deadline).await?;

    Ok(read.success && read.stdout.trim_ascii() == b"true")
}

/* only a sparse index flags out-of-cone rows */
async fn read_sparse(
    index: &Path,
    at: &Located,
    head: &str,
    deadline: Deadline,
) -> Result<(), CaptureFail> {
    let args = ["-c", "index.sparse=true", "read-tree", "--reset", head];
    let child = isolated(&at.toplevel, &args)
        .env("GIT_INDEX_FILE", index)
        .spawn()
        .map_err(|error| CaptureFail::Failed(format!("cannot start git read-tree: {error}")))?;
    let output = wait_bounded(child, deadline.left("read-tree")?, "git read-tree").await?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);

        return Err(CaptureFail::Failed(format!(
            "git read-tree: {}",
            stderr.trim()
        )));
    }

    Ok(())
}
