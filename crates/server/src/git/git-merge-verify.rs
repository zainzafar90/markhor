use std::path::Path;

use markhor_contract::git_status::PrState;
use markhor_contract::reply::ErrorCode;

use crate::git::pr_target::find_target;
use crate::op_error::OpError;

/* merge was sent; host's outcome is unknown */
fn unconfirmed() -> OpError {
    OpError::rejected(
        ErrorCode::GhTimeout,
        "the merge was sent but GitHub's answer could not be read; check the pull request before merging again",
    )
}

/* auto-merge/queues leave PR open; failed read isn't queued */
pub async fn host_merged(dir: &Path, branch: &str, repo: &str) -> Result<bool, OpError> {
    match find_target(dir, branch, repo).await {
        Ok(Some(target)) => Ok(target.summary.state == Some(PrState::Merged)),
        Ok(None) => Err(unconfirmed()),
        Err(error) => {
            tracing::warn!(%error, "could not confirm the merge");

            Err(unconfirmed())
        }
    }
}
