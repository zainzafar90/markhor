use markhor_contract::ids::ProjectId;
use markhor_contract::worktree::Worktree;

use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::row::select_worktrees;

/* newest live worktree linked to this pr */
pub async fn find_pr_worktree(
    store: &Store,
    project: ProjectId,
    number: u64,
) -> Result<Option<Worktree>, OpError> {
    store
        .read(move |conn| {
            let linked = select_worktrees(
                conn,
                "project_id = ?1 AND kind = 'folder' AND state <> 'removed' AND pr_number IS NOT NULL",
                &project.to_string(),
            )?;

            Ok(linked
                .into_iter()
                .find(|worktree| worktree.pr_number == Some(number)))
        })
        .await
}
