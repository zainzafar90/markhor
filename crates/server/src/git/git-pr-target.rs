use std::path::Path;

use markhor_contract::git_status::PrSummary;
use markhor_contract::reply::ErrorCode;
use serde_json::Value;

use crate::git::pr_query::read_pr_text;
use crate::git::pr_read::{head_of, parse_pr};
use crate::op_error::OpError;
use crate::pull_request::view::repo_of_url;

pub struct PrTarget {
    pub summary: PrSummary,
    pub branch: String,
    pub head: String,
}

/* the answer must come from the repo asked, never gh's default */
pub async fn find_target(
    dir: &Path,
    branch: &str,
    repo: &str,
) -> Result<Option<PrTarget>, OpError> {
    let Some(text) = read_pr_text(dir, branch, Some(repo)).await? else {
        return Ok(None);
    };
    let summary = parse_pr(&text)?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|error| OpError::rejected(ErrorCode::GitFailed, format!("gh pr view: {error}")))?;
    let head = head_of(&value).ok_or_else(|| {
        OpError::rejected(
            ErrorCode::GitFailed,
            "gh pr view printed no valid head commit",
        )
    })?;
    let answered = value["url"].as_str().and_then(repo_of_url);

    if !answered.is_some_and(|answered| answered.eq_ignore_ascii_case(repo)) {
        return Err(OpError::rejected(
            ErrorCode::GitFailed,
            "the pull request belongs to another repository",
        ));
    }

    let head_branch = value["headRefName"]
        .as_str()
        .filter(|name| *name == branch)
        .ok_or_else(|| {
            OpError::rejected(
                ErrorCode::GitFailed,
                "the pull request belongs to another branch; refresh before merging",
            )
        })?;

    Ok(Some(PrTarget {
        summary,
        branch: head_branch.to_owned(),
        head: head.to_owned(),
    }))
}
