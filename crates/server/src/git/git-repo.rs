use std::path::{Path, PathBuf};

use markhor_contract::reply::ErrorCode;

use crate::git::command::{READ_STEP, Tool, ToolError, run, run_ok};
use crate::op_error::OpError;

pub async fn git(dir: &Path, args: &[&str]) -> Result<String, ToolError> {
    run_ok(Tool::Git, dir, args, READ_STEP).await
}

/* a work tree with at least one commit */
pub async fn require_repo(dir: &Path) -> Result<(), OpError> {
    if !dir.is_dir() {
        return Err(not_a_repo());
    }

    let inside = run(
        Tool::Git,
        dir,
        &["rev-parse", "--is-inside-work-tree"],
        READ_STEP,
    )
    .await?;

    if !inside.success || inside.stdout.trim() != "true" {
        return Err(not_a_repo());
    }

    let head = run(
        Tool::Git,
        dir,
        &["rev-parse", "--verify", "-q", "HEAD"],
        READ_STEP,
    )
    .await?;

    if !head.success {
        return Err(OpError::rejected(
            ErrorCode::NotAGitRepo,
            "the repository has no commit yet",
        ));
    }

    Ok(())
}

pub fn is_not_a_repo(stderr: &str) -> bool {
    stderr.contains("not a git repository")
}

pub fn not_a_repo() -> OpError {
    OpError::rejected(ErrorCode::NotAGitRepo, "the folder is not a git repository")
}

/* None on a detached HEAD */
pub async fn current_branch(dir: &Path) -> Result<Option<String>, ToolError> {
    let output = run(
        Tool::Git,
        dir,
        &["symbolic-ref", "--short", "-q", "HEAD"],
        READ_STEP,
    )
    .await?;

    if output.success {
        return Ok(Some(output.stdout.trim().to_owned()));
    }

    if output.code == Some(1) {
        return Ok(None);
    }

    Err(ToolError::Failed(format!(
        "git symbolic-ref failed: {}",
        output.stderr
    )))
}

pub async fn commit_of(dir: &Path, rev: &str) -> Result<String, ToolError> {
    git(
        dir,
        &["rev-parse", "--verify", "-q", &format!("{rev}^{{commit}}")],
    )
    .await
}

pub async fn has_remote(dir: &Path) -> Result<bool, ToolError> {
    Ok(!git(dir, &["remote"]).await?.is_empty())
}

pub async fn common_dir(dir: &Path) -> Result<PathBuf, ToolError> {
    let text = git(
        dir,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .await?;

    Ok(PathBuf::from(text))
}

pub async fn uncommitted(dir: &Path) -> Result<u32, ToolError> {
    let text = git(dir, &["status", "--porcelain"]).await?;

    Ok(count(text.lines().filter(|line| !line.is_empty()).count()))
}

/* not on upstream, else not on base */
pub async fn unpushed(dir: &Path, branch: &str, base_branch: &str) -> Result<u32, ToolError> {
    let upstream = format!("{branch}@{{upstream}}");

    let tracked = run(
        Tool::Git,
        dir,
        &[
            "rev-parse",
            "--abbrev-ref",
            "--symbolic-full-name",
            &upstream,
        ],
        READ_STEP,
    )
    .await?;

    let against = if tracked.success {
        tracked.stdout.trim().to_owned()
    } else {
        base_branch.to_owned()
    };

    let text = git(
        dir,
        &["rev-list", "--count", &format!("{against}..{branch}")],
    )
    .await?;

    text.parse()
        .map_err(|_| ToolError::Failed(format!("git rev-list printed {text}")))
}

/* new commits that base already contains */
pub async fn merged_into_base(
    dir: &Path,
    branch: &str,
    base_branch: &str,
    base_commit: &str,
) -> Result<bool, ToolError> {
    if commit_of(dir, branch).await? == base_commit {
        return Ok(false);
    }

    let output = run(
        Tool::Git,
        dir,
        &["merge-base", "--is-ancestor", branch, base_branch],
        READ_STEP,
    )
    .await?;

    match output.code {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(ToolError::Failed(format!(
            "git merge-base failed: {}",
            output.stderr
        ))),
    }
}

pub async fn branch_exists(dir: &Path, branch: &str) -> Result<bool, ToolError> {
    ref_exists(dir, &format!("refs/heads/{branch}")).await
}

pub async fn remote_branch_exists(dir: &Path, branch: &str) -> Result<bool, ToolError> {
    ref_exists(dir, &format!("refs/remotes/{branch}")).await
}

async fn ref_exists(dir: &Path, reference: &str) -> Result<bool, ToolError> {
    let output = run(
        Tool::Git,
        dir,
        &["show-ref", "--verify", "-q", reference],
        READ_STEP,
    )
    .await?;

    Ok(output.success)
}

fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
