use std::path::Path;

use crate::git::repo::git;
use crate::op_error::OpError;
use crate::worktree::add::AddedWorktree;
use crate::worktree::ctx::WorktreeCtx;

pub async fn rollback_created(
    ctx: &WorktreeCtx,
    project: &Path,
    added: &AddedWorktree,
) -> Result<(), OpError> {
    if !added.created {
        return Ok(());
    }

    let _guard = ctx
        .folders
        .acquire_or_busy(&added.folder, std::time::Duration::from_secs(30))
        .await?;
    let folder = added.folder.clone();
    let recorded = ctx
        .store
        .read(move |conn| {
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM worktrees WHERE path = ?1",
                [folder],
                |row| row.get(0),
            )?;

            Ok(count > 0)
        })
        .await?;

    if recorded {
        return Ok(());
    }

    git(project, &["worktree", "remove", &added.folder]).await?;
    git(project, &["branch", "-d", &added.branch]).await?;

    Ok(())
}
