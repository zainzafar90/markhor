use std::path::Path;

use zenro_contract::git_status::PrSummary;
use zenro_contract::reply::ErrorCode;

use crate::git::action_run::{refuse, step};
use crate::git::command::{READ_STEP, Tool, run};
use crate::git::pr_read::find_pr;
use crate::import::source::host_name;
use crate::op_error::OpError;

const SIGNED_OUT: &[&str] = &[
    "gh auth login",
    "not logged in",
    "http 401",
    "bad credentials",
];

/* gh says its login is missing or rejected */
pub fn is_signed_out(stderr: &str) -> bool {
    let text = stderr.to_lowercase();

    SIGNED_OUT.iter().any(|needle| text.contains(needle))
}

/* names the machine, since gh login is per host */
pub fn signed_out_message() -> String {
    format!(
        "gh is not signed in on {}; run gh auth login there",
        host_name()
    )
}

pub fn gh_signed_out() -> OpError {
    OpError::rejected(ErrorCode::GhLoggedOut, signed_out_message())
}

/* gh installed and logged in, checked lazily */
pub async fn require_gh(dir: &Path) -> Result<(), OpError> {
    let status = run(Tool::Gh, dir, &["auth", "status"], READ_STEP).await?;

    if !status.success {
        return Err(refuse(Tool::Gh, dir, &["auth", "status"], &status).await);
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
