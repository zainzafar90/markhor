use std::path::Path;

use markhor_contract::worktree_base::BaseFetch;

use crate::git::repo::{branch_exists, commit_of};
use crate::op_error::OpError;
use crate::worktree::base::ResolvedBase;

pub async fn local_fallback(
    project: &Path,
    branch: &str,
    fetch: BaseFetch,
) -> Result<ResolvedBase, OpError> {
    if !branch_exists(project, branch).await? {
        return Err(OpError::invalid(format!(
            "fetch failed and local branch {branch:.60} is unavailable; reconnect before creating this worktree"
        )));
    }

    Ok(ResolvedBase {
        name: branch.to_owned(),
        commit: commit_of(project, &format!("refs/heads/{branch}")).await?,
        fetch: Some(fetch),
    })
}
