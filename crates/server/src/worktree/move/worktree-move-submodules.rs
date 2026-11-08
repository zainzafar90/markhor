/* ported from T3 Code (MIT): apps/server/src/vcs/worktreeRemoval.ts */
use std::path::Path;

use markhor_contract::reply::ErrorCode;

use crate::git::command::{READ_STEP, Tool, run_ok};
use crate::op_error::OpError;

const GITLINK_MODE: &str = "160000 ";

fn gitlink_path(entry: &str) -> Option<&str> {
    let (stage, path) = entry.split_once('\t')?;

    stage.starts_with(GITLINK_MODE).then_some(path)
}

fn present(target: &Path) -> bool {
    /* unreadable counts as present */
    target.try_exists().unwrap_or(true)
}

pub async fn has_submodules(folder: &Path) -> Result<bool, OpError> {
    let admin = run_ok(
        Tool::Git,
        folder,
        &["rev-parse", "--absolute-git-dir"],
        READ_STEP,
    )
    .await?;

    if present(&Path::new(&admin).join("modules")) {
        return Ok(true);
    }

    let index = run_ok(Tool::Git, folder, &["ls-files", "--stage", "-z"], READ_STEP).await?;

    Ok(index
        .split('\0')
        .filter_map(gitlink_path)
        .any(|path| present(&folder.join(path).join(".git"))))
}

pub async fn require_no_submodules(folder: &Path) -> Result<(), OpError> {
    if !has_submodules(folder).await? {
        return Ok(());
    }

    Err(OpError::rejected(
        ErrorCode::FileConflict,
        "this worktree contains submodules, which cannot be moved or removed",
    ))
}

#[cfg(test)]
mod tests {
    use super::gitlink_path;

    #[test]
    fn only_gitlink_entries_name_a_submodule_path() {
        assert_eq!(gitlink_path("160000 abc 0\tvendor/lib"), Some("vendor/lib"));
        assert_eq!(gitlink_path("100644 abc 0\tREADME.md"), None);
        assert_eq!(gitlink_path(""), None);
    }
}
