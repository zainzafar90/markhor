use std::path::Path;

use crate::git::action_run::{refuse_with_hook, run_publish};
use crate::git::command::Tool;
use crate::git::repo::git;
use crate::op_error::OpError;
use crate::pull_request::repo::{host_and_repo_of_remote, remote_name};
use crate::pull_request::write_stop::WriteStop;

/* push url must name this repo */
pub async fn lease_remote(dir: &Path, repo: &str) -> Result<Option<String>, OpError> {
    let name = remote_name(dir).await?;
    let url = git(dir, &["remote", "get-url", "--push", "--", &name]).await?;
    let pushes_here =
        host_and_repo_of_remote(&url).is_some_and(|(_, found)| found.eq_ignore_ascii_case(repo));

    Ok(pushes_here.then_some(name))
}

/* caller checked branch_ok and valid_oid */
pub async fn delete_leased(
    dir: &Path,
    remote: &str,
    branch: &str,
    sha: &str,
) -> Result<(), WriteStop> {
    let lease = format!("--force-with-lease=refs/heads/{branch}:{sha}");
    let gone = format!(":refs/heads/{branch}");
    let args = ["push", "--porcelain", &lease, "--", remote, &gone];
    let (output, hook) = run_publish(Tool::Git, dir, &args)
        .await
        .map_err(OpError::from)?;

    if output.success {
        return Ok(());
    }

    if output.stdout.contains("stale info") {
        return Err(OpError::invalid("the branch has new commits since the merge").into());
    }

    Err(refuse_with_hook(Tool::Git, dir, &args, &output, hook)
        .await
        .into())
}

#[cfg(test)]
#[path = "pull-request-write-lease-tests.rs"]
mod tests;
