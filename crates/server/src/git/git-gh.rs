use std::path::Path;

use serde_json::Value;
use zenro_contract::git_status::PrSummary;
use zenro_contract::reply::ErrorCode;

use crate::git::action_run::step;
use crate::git::command::{READ_STEP, Tool, run};
use crate::git::pr_read::find_pr;
use crate::op_error::OpError;

/* gh installed and logged in, checked lazily */
pub async fn require_gh(dir: &Path) -> Result<(), OpError> {
    let status = run(Tool::Gh, dir, &["auth", "status"], READ_STEP).await?;

    if !status.success {
        return Err(OpError::rejected(
            ErrorCode::GhLoggedOut,
            "gh is not logged in on this server; run gh auth login there",
        ));
    }

    Ok(())
}

/* a private repo named after the folder */
pub async fn create_github_repo(project: &Path) -> Result<String, OpError> {
    require_gh(project).await?;

    let name = project
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| OpError::invalid("the project folder has no usable name"))?;
    let args = [
        "repo",
        "create",
        name,
        "--private",
        "--source",
        ".",
        "--remote",
        "origin",
    ];
    let out = step(Tool::Gh, project, &args).await?.stdout;

    Ok(out.trim().lines().last().unwrap_or("").trim().to_owned())
}

pub async fn open_pr(
    dir: &Path,
    branch: &str,
    base: &str,
    title: &str,
    body: &str,
) -> Result<PrSummary, OpError> {
    let args = [
        "pr", "create", "--head", branch, "--base", base, "--title", title, "--body", body,
    ];

    step(Tool::Gh, dir, &args).await?;

    find_pr(dir, branch)
        .await?
        .ok_or_else(|| OpError::rejected(ErrorCode::GitFailed, "gh made the PR but cannot find it"))
}

/* the flag for the merge method the repo allows, GitHub's own order */
pub fn merge_flag(repo: &Value) -> &'static str {
    let allowed = |key: &str| repo[key].as_bool() == Some(true);

    if allowed("mergeCommitAllowed") {
        return "--merge";
    }

    if allowed("squashMergeAllowed") {
        return "--squash";
    }

    "--rebase"
}

pub async fn repo_merge_flag(dir: &Path) -> Result<&'static str, OpError> {
    let fields = "mergeCommitAllowed,squashMergeAllowed,rebaseMergeAllowed";
    let out = step(Tool::Gh, dir, &["repo", "view", "--json", fields]).await?;
    let repo: Value = serde_json::from_str(&out.stdout).map_err(|error| {
        OpError::rejected(ErrorCode::GitFailed, format!("gh repo view: {error}"))
    })?;

    Ok(merge_flag(&repo))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::merge_flag;

    #[test]
    fn the_merge_flag_follows_what_the_repo_allows() {
        let all = json!({ "mergeCommitAllowed": true, "squashMergeAllowed": true });
        let squash_only = json!({ "mergeCommitAllowed": false, "squashMergeAllowed": true });
        let rebase_only = json!({ "mergeCommitAllowed": false, "squashMergeAllowed": false });

        assert_eq!(merge_flag(&all), "--merge");
        assert_eq!(merge_flag(&squash_only), "--squash");
        assert_eq!(merge_flag(&rebase_only), "--rebase");
    }
}
