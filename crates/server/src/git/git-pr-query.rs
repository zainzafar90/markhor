use std::path::Path;

use markhor_contract::reply::ErrorCode;
use serde_json::Value;

use crate::git::action_run::refuse;
use crate::git::command::{READ_STEP, Tool, run};
use crate::op_error::OpError;

const FIELDS: &str = "number,url,state,isDraft,statusCheckRollup,headRefName,headRefOid";

/* repo: a merge names it; the status read leaves it to gh */
pub async fn read_pr_text(
    dir: &Path,
    branch: &str,
    repo: Option<&str>,
) -> Result<Option<String>, OpError> {
    let scope: &[&str] = match repo {
        Some(repo) => &["--repo", repo],
        None => &[],
    };
    let numeric = !branch.is_empty() && branch.bytes().all(|byte| byte.is_ascii_digit());

    if numeric {
        for state in ["open", "all"] {
            let mut args = vec![
                "pr", "list", "--head", branch, "--state", state, "--limit", "1", "--json", FIELDS,
            ];

            args.extend_from_slice(scope);

            let Some(text) = query(dir, &args).await? else {
                continue;
            };
            let listed: Vec<Value> = serde_json::from_str(&text).map_err(invalid_list)?;

            if let Some(value) = listed.into_iter().next() {
                return serde_json::to_string(&value)
                    .map(Some)
                    .map_err(invalid_list);
            }
        }

        return Ok(None);
    }

    let mut args = vec!["pr", "view", branch, "--json", FIELDS];

    args.extend_from_slice(scope);
    query(dir, &args).await
}

async fn query(dir: &Path, args: &[&str]) -> Result<Option<String>, OpError> {
    let output = run(Tool::Gh, dir, args, READ_STEP).await?;

    if output.success {
        return Ok(Some(output.stdout));
    }

    if output
        .stderr
        .to_lowercase()
        .contains("no pull requests found")
    {
        return Ok(None);
    }

    Err(refuse(Tool::Gh, dir, args, &output).await)
}

fn invalid_list(error: serde_json::Error) -> OpError {
    OpError::rejected(ErrorCode::GitFailed, format!("gh pr list: {error}"))
}
