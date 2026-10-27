use std::path::Path;

use crate::git::command::{PUBLISH_STEP, Tool, run_ok};
use crate::worktree::add::AddedWorktree;

/* undo add_worktree for a call that was refused after its folder was made; best effort */
pub async fn discard_worktree(project: &Path, added: &AddedWorktree) {
    let steps: [Vec<&str>; 2] = [
        vec!["worktree", "remove", "--force", &added.folder],
        vec!["branch", "-D", &added.branch],
    ];

    for args in steps {
        if let Err(error) = run_ok(Tool::Git, project, &args, PUBLISH_STEP).await {
            tracing::warn!(%error, branch = %added.branch, "refused worktree not fully removed");
        }
    }
}
