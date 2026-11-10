use markhor_contract::git_status::PrState;
use markhor_contract::pull_request_detail::PrHeader;

use crate::git::pr_read::valid_oid;
use crate::op_error::OpError;
use crate::pull_request::gh::{GH_DEADLINE, read_text};
use crate::pull_request::repo::repo_ok;
use crate::pull_request::write_host::{branch_ok, require_state};
use crate::pull_request::write_run::gh_write;
use crate::pull_request::write_send::Target;
use crate::pull_request::write_stop::WriteStop;

const READ_CAP: usize = 16 * 1024;
const RUNS_CAP: usize = 20;

/* no pulls listed: match branch and fork */
fn runs_filter(number: u64, branch: &str, fork: &str) -> String {
    format!(
        r#".workflow_runs[] | select(.head_repository.full_name != .repository.full_name) | select(any(.pull_requests[]?; .number == {number}) or ((.pull_requests // [] | length) == 0 and .head_branch == "{branch}" and .head_repository.full_name == "{fork}")) | .id"#
    )
}

/* the fork the pull request comes from */
async fn head_fork(target: &Target<'_>) -> Result<String, WriteStop> {
    let path = format!("repos/{}/pulls/{}", target.scope.repo, target.number);
    let args = ["api", path.as_str(), "--jq", ".head.repo.full_name // \"\""];
    let text = read_text(target.scope.dir, &args, READ_CAP).await?;
    let fork = text.trim();

    if !repo_ok(fork) {
        return Err(OpError::invalid("the pull request's fork is unknown or gone").into());
    }

    Ok(fork.to_owned())
}

/* fork runs here awaiting a maintainer */
async fn waiting_runs(target: &Target<'_>, header: &PrHeader) -> Result<Vec<u64>, WriteStop> {
    if !valid_oid(&header.head_sha) || !branch_ok(&header.head_branch) {
        return Err(OpError::invalid("the pull request head is unknown").into());
    }

    let path = format!(
        "repos/{}/actions/runs?status=action_required&head_sha={}&per_page=50",
        target.scope.repo, header.head_sha
    );
    let fork = head_fork(target).await?;
    let jq = runs_filter(target.number, &header.head_branch, &fork);
    let args = ["api", path.as_str(), "--jq", jq.as_str()];
    let text = read_text(target.scope.dir, &args, READ_CAP).await?;
    let mut ids: Vec<u64> = Vec::new();

    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let id = line.trim().parse::<u64>().ok().filter(|id| *id > 0);

        ids.push(id.ok_or_else(|| OpError::invalid("the host sent an unusable run id"))?);
    }

    ids.dedup();

    if ids.is_empty() {
        return Err(OpError::invalid("no workflow run is waiting for approval").into());
    }

    if ids.len() > RUNS_CAP {
        return Err(OpError::invalid("too many runs to approve here; use GitHub").into());
    }

    Ok(ids)
}

pub async fn approve(target: &Target<'_>, header: &PrHeader) -> Result<(), WriteStop> {
    require_state(
        header,
        &[PrState::Open, PrState::Draft],
        "the pull request is not open",
    )?;

    let ids = waiting_runs(target, header).await?;

    for (started, id) in ids.iter().enumerate() {
        let path = format!("repos/{}/actions/runs/{id}/approve", target.scope.repo);
        let args = ["api", path.as_str(), "--method", "POST"];

        if let Err(failure) = gh_write(target.scope.dir, &args, None, GH_DEADLINE).await {
            return Err(match started {
                0 => WriteStop::Gh(failure),
                _ => WriteStop::Partial { started, failure },
            });
        }
    }

    Ok(())
}

#[cfg(test)]
#[path = "pull-request-write-approve-tests.rs"]
mod tests;
