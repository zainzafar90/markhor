use std::path::Path;

use serde_json::Value;
use zenro_contract::git_status::PrSummary;
use zenro_contract::reply::ErrorCode;

use crate::git::pr_query::read_pr_text;
use crate::git::pr_read::parse_pr;
use crate::op_error::OpError;

pub struct PrTarget {
    pub summary: PrSummary,
    pub branch: String,
    pub head: String,
}

pub async fn find_target(dir: &Path, branch: &str) -> Result<Option<PrTarget>, OpError> {
    let Some(text) = read_pr_text(dir, branch).await? else {
        return Ok(None);
    };
    let summary = parse_pr(&text)?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|error| OpError::rejected(ErrorCode::GitFailed, format!("gh pr view: {error}")))?;
    let head = value["headRefOid"]
        .as_str()
        .filter(|head| {
            matches!(head.len(), 40 | 64) && head.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
        .ok_or_else(|| {
            OpError::rejected(
                ErrorCode::GitFailed,
                "gh pr view printed no valid head commit",
            )
        })?;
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
