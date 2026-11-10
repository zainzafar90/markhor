use markhor_contract::git_status::PrState;
use markhor_contract::pull_request_detail::PrHeader;
use markhor_contract::pull_request_facts::PrFailureClass;
use markhor_contract::pull_request_write::PrWrite;
use serde_json::json;

use crate::git::pr_read::valid_oid;
use crate::op_error::OpError;
use crate::pull_request::gh::{GH_DEADLINE, read_text};
use crate::pull_request::write_approve::approve;
use crate::pull_request::write_lease::{delete_leased, lease_remote};
use crate::pull_request::write_people::{request_reviewers, set_labels};
use crate::pull_request::write_reaction::node_id_of;
use crate::pull_request::write_run::gh_write;
use crate::pull_request::write_send::Target;
use crate::pull_request::write_stop::WriteStop;

const READ_CAP: usize = 16 * 1024;
const REVERT: &str =
    "mutation($id:ID!){revertPullRequest(input:{pullRequestId:$id}){pullRequest{id}}}";

/* one click each; confirms live in the client */
pub fn is_host_action(write: &PrWrite) -> bool {
    matches!(
        write,
        PrWrite::UpdateBranch {}
            | PrWrite::DeleteBranch {}
            | PrWrite::Revert {}
            | PrWrite::ApproveWorkflows {}
            | PrWrite::Labels { .. }
            | PrWrite::Reviewers { .. }
    )
}

pub async fn host_action(
    target: &Target<'_>,
    header: &PrHeader,
    write: &PrWrite,
) -> Result<(), WriteStop> {
    match write {
        PrWrite::UpdateBranch {} => update_branch(target, header).await,
        PrWrite::DeleteBranch {} => delete_branch(target, header).await,
        PrWrite::Revert {} => revert(target, header).await,
        PrWrite::ApproveWorkflows {} => approve(target, header).await,
        PrWrite::Labels { add, remove } => set_labels(target, header, add, remove).await,
        PrWrite::Reviewers {
            logins,
            team_slugs,
            on,
        } => request_reviewers(target, header, (logins, team_slugs), *on).await,
        _ => Err(OpError::invalid("that write has its own path").into()),
    }
}

pub fn require_state(header: &PrHeader, allowed: &[PrState], rule: &str) -> Result<(), OpError> {
    if allowed.contains(&header.state) {
        return Ok(());
    }

    Err(OpError::invalid(rule))
}

/* joins an api path; no dots-only parts */
pub fn branch_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && !name.starts_with(['-', '/', '.'])
        && !name.ends_with(['/', '.'])
        && !name.contains("..")
        && !name.contains("//")
        && !name.ends_with(".lock")
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-' | b'/'))
}

async fn update_branch(target: &Target<'_>, header: &PrHeader) -> Result<(), WriteStop> {
    let rule = "only an open pull request can take its base branch in";

    require_state(header, &[PrState::Open, PrState::Draft], rule)?;

    let path = format!(
        "repos/{}/pulls/{}/update-branch",
        target.scope.repo, target.number
    );
    let args = ["api", path.as_str(), "--method", "PUT", "--input", "-"];
    let body = json!({ "expected_head_sha": target.head }).to_string();

    Ok(gh_write(
        target.scope.dir,
        &args,
        Some(body.into_bytes()),
        GH_DEADLINE,
    )
    .await?)
}

async fn read_line(target: &Target<'_>, path: &str, jq: &str) -> Result<String, WriteStop> {
    let args = ["api", path, "--jq", jq];
    let text = read_text(target.scope.dir, &args, READ_CAP).await?;

    Ok(text.trim().to_owned())
}

async fn delete_branch(target: &Target<'_>, header: &PrHeader) -> Result<(), WriteStop> {
    let repo = target.scope.repo;

    require_state(
        header,
        &[PrState::Merged],
        "only a merged pull request's branch goes",
    )?;

    let branch = header.head_branch.as_str();

    if !branch_ok(branch) || !valid_oid(&header.head_sha) {
        return Err(OpError::invalid("the head branch has no usable name").into());
    }

    let pull = format!("repos/{repo}/pulls/{}", target.number);
    let jq = r#"[.head.repo.full_name // "", .base.repo.default_branch // ""] | join(" ")"#;
    let facts = read_line(target, &pull, jq).await?;
    let (head_repo, default) = facts.split_once(' ').unwrap_or((facts.as_str(), ""));

    if !head_repo.eq_ignore_ascii_case(repo) {
        return Err(OpError::invalid("the branch is in a fork; delete it there").into());
    }

    if branch == header.base_branch || branch == default {
        return Err(OpError::invalid("that branch is the base or default branch").into());
    }

    let live = format!("repos/{repo}/git/ref/heads/{branch}");
    let sha = match read_line(target, &live, ".object.sha").await {
        Err(WriteStop::Gh(failure)) if failure.class == PrFailureClass::PrNotFound => {
            return Err(OpError::invalid("the branch is already gone").into());
        }
        other => other?,
    };

    if !sha.eq_ignore_ascii_case(&header.head_sha) {
        return Err(OpError::invalid("the branch has new commits since the merge").into());
    }

    let dir = target.scope.dir;

    if let Some(remote) = lease_remote(dir, repo).await? {
        return delete_leased(dir, &remote, branch, &header.head_sha).await;
    }

    /* no matching remote: unleased, races a push */
    let path = format!("repos/{repo}/git/refs/heads/{branch}");
    let args = ["api", path.as_str(), "--method", "DELETE"];

    Ok(gh_write(target.scope.dir, &args, None, GH_DEADLINE).await?)
}

async fn revert(target: &Target<'_>, header: &PrHeader) -> Result<(), WriteStop> {
    require_state(
        header,
        &[PrState::Merged],
        "only a merged pull request can be reverted",
    )?;

    let path = format!("repos/{}/pulls/{}", target.scope.repo, target.number);
    let node = node_id_of(&read_line(target, &path, ".node_id").await?)?;
    let body = json!({ "query": REVERT, "variables": { "id": node } }).to_string();
    let args = ["api", "graphql", "--input", "-"];

    Ok(gh_write(
        target.scope.dir,
        &args,
        Some(body.into_bytes()),
        GH_DEADLINE,
    )
    .await?)
}

#[cfg(test)]
#[path = "pull-request-write-host-tests.rs"]
mod tests;
