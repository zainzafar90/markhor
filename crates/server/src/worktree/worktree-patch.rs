use std::collections::BTreeSet;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use zenro_contract::reply::ErrorCode;

use crate::git::command::{PUBLISH_STEP, Tool, command, run, run_command, run_ok};
use crate::op_error::OpError;

const MAX_UNTRACKED: usize = 500;

/* tracked edits as a patch; new files travel by copy */
pub struct Changes {
    pub patch: Vec<u8>,
    pub tracked: Vec<String>,
    pub untracked: Vec<String>,
}

impl Changes {
    pub fn paths(&self) -> BTreeSet<&str> {
        self.tracked
            .iter()
            .chain(&self.untracked)
            .map(String::as_str)
            .collect()
    }
}

fn names(text: &str) -> Vec<String> {
    text.split('\0')
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

pub async fn dirty_paths(dir: &Path) -> Result<Vec<String>, OpError> {
    Ok(changes_since(dir, "HEAD")
        .await?
        .paths()
        .into_iter()
        .map(str::to_owned)
        .collect())
}

/* everything that differs from `base` in this folder */
pub async fn changes_since(dir: &Path, base: &str) -> Result<Changes, OpError> {
    let patch = run_command(
        Tool::Git,
        command(
            Tool::Git,
            dir,
            &["diff", "--binary", "--no-ext-diff", "--no-textconv", base],
        ),
        "git diff",
        PUBLISH_STEP,
    )
    .await?;
    let tracked = run(
        Tool::Git,
        dir,
        &["diff", "--name-only", "-z", base],
        PUBLISH_STEP,
    )
    .await?;
    let untracked = run(
        Tool::Git,
        dir,
        &["ls-files", "--others", "--exclude-standard", "-z"],
        PUBLISH_STEP,
    )
    .await?;

    if !patch.status.success() || !tracked.success || !untracked.success {
        return Err(OpError::rejected(
            ErrorCode::GitFailed,
            "git could not list the changes",
        ));
    }

    let untracked = names(&untracked.stdout);

    if untracked.len() > MAX_UNTRACKED {
        return Err(OpError::invalid("too many new files to move"));
    }

    Ok(Changes {
        patch: patch.stdout,
        tracked: names(&tracked.stdout),
        untracked,
    })
}

/* checked first, so a refusal changes nothing */
pub async fn apply_patch(dir: &Path, patch: &[u8], reverse: bool) -> Result<(), OpError> {
    if patch.is_empty() {
        return Ok(());
    }

    let file = std::env::temp_dir().join(format!("zenro-move-{}.patch", uuid::Uuid::now_v7()));

    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&file)
        .and_then(|mut output| output.write_all(patch))
        .map_err(|error| OpError::Persistence(format!("patch file: {error}")))?;

    let path = file.to_string_lossy().into_owned();
    let direction: &[&str] = if reverse { &["-R"] } else { &[] };
    let mut check = vec!["apply", "--binary", "--check"];
    let mut apply = vec!["apply", "--binary"];

    check.extend(direction);
    apply.extend(direction);
    check.push(&path);
    apply.push(&path);

    let result = match run_ok(Tool::Git, dir, &check, PUBLISH_STEP).await {
        Ok(_) => run_ok(Tool::Git, dir, &apply, PUBLISH_STEP)
            .await
            .map(|_| ()),
        Err(error) => Err(error),
    };

    if let Err(error) = std::fs::remove_file(&file) {
        tracing::warn!(%error, "move patch file not removed");
    }

    result.map_err(|error| OpError::rejected(ErrorCode::FileConflict, error.to_string()))
}

/* plain files only; an existing target or a link refuses the whole move */
pub fn check_untracked(from: &Path, to: &Path, files: &[String]) -> Result<(), OpError> {
    for name in files {
        let meta = std::fs::symlink_metadata(from.join(name))
            .map_err(|error| OpError::Persistence(format!("{name:.60}: {error}")))?;

        if !meta.is_file() {
            return Err(OpError::rejected(
                ErrorCode::FileConflict,
                format!("{name:.60} is not a plain file, so it cannot move"),
            ));
        }

        if std::fs::symlink_metadata(to.join(name)).is_ok() {
            return Err(OpError::rejected(
                ErrorCode::FileConflict,
                format!("{name:.60} already exists on the other side"),
            ));
        }
    }

    Ok(())
}

pub fn copy_untracked(from: &Path, to: &Path, files: &[String]) -> Result<(), OpError> {
    check_untracked(from, to, files)?;

    crate::worktree::untracked_copy::copy_files(from, to, files)
}

pub fn remove_untracked(dir: &Path, files: &[String]) {
    for name in files {
        if let Err(error) = std::fs::remove_file(dir.join(name)) {
            tracing::warn!(%error, "moved file not removed from the old side");
        }
    }
}

pub fn conflicts(left: &BTreeSet<&str>, right: &[String]) -> Vec<String> {
    right
        .iter()
        .filter(|path| left.contains(path.as_str()))
        .take(10)
        .cloned()
        .collect()
}
