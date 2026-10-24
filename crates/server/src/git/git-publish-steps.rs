use std::path::Path;

use zenro_contract::reply::ErrorCode;

use crate::git::command::{PUBLISH_STEP, READ_STEP, Tool, ToolError, failure, run, run_ok};
use crate::git::repo::{branch_exists, current_branch, git};
use crate::op_error::OpError;

pub struct PullRequest {
    pub url: String,
    pub number: u64,
}

async fn publish_git(dir: &Path, args: &[&str]) -> Result<String, ToolError> {
    run_ok(Tool::Git, dir, args, PUBLISH_STEP).await
}

pub async fn check_out(dir: &Path, branch: &str) -> Result<(), OpError> {
    if current_branch(dir).await?.as_deref() == Some(branch) {
        return Ok(());
    }

    let args: &[&str] = if branch_exists(dir, branch).await? {
        &["checkout", branch]
    } else {
        &["checkout", "-b", branch]
    };

    publish_git(dir, args).await?;

    Ok(())
}

/* git add -A then commit; false when clean */
pub async fn commit_all(dir: &Path, message: Option<&str>, title: &str) -> Result<bool, OpError> {
    let args = ["status", "--porcelain"];
    let output = run(Tool::Git, dir, &args, READ_STEP).await?;

    if !output.success {
        return Err(failure(Tool::Git, &args, &output).into());
    }

    let status = output.stdout;

    if status.trim().is_empty() {
        return Ok(false);
    }

    let message = match message {
        Some(message) => message.to_owned(),
        None => template(title, &status),
    };

    publish_git(dir, &["add", "-A"]).await?;
    publish_git(dir, &["commit", "-q", "-m", &message]).await?;

    Ok(true)
}

/* title, blank line, one line per changed path */
pub fn template(title: &str, porcelain: &str) -> String {
    let paths: Vec<String> = porcelain
        .lines()
        .filter_map(|line| line.get(3..))
        .map(|path| format!("- {}", path.rsplit(" -> ").next().unwrap_or(path)))
        .collect();

    format!("{title}\n\n{}", paths.join("\n"))
}

pub async fn ahead_of(dir: &Path, base: &str, branch: &str) -> Result<u32, OpError> {
    let text = git(dir, &["rev-list", "--count", &format!("{base}..{branch}")]).await?;

    text.parse().map_err(|_| {
        OpError::rejected(ErrorCode::GitFailed, format!("git rev-list printed {text}"))
    })
}

/* gh present and logged in, checked only when needed */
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
    let out = run_ok(Tool::Gh, project, &args, PUBLISH_STEP).await?;

    Ok(out.lines().last().unwrap_or("").trim().to_owned())
}

/* true when something was sent */
pub async fn push(dir: &Path, branch: &str) -> Result<bool, OpError> {
    let args = ["push", "--porcelain", "-u", "origin", branch];
    let output = run(Tool::Git, dir, &args, PUBLISH_STEP).await?;

    if output.success {
        return Ok(!output.stdout.contains("[up to date]"));
    }

    if output.stdout.contains("[rejected]") || output.stderr.contains("[rejected]") {
        return Err(OpError::rejected(
            ErrorCode::PushRejected,
            "the remote has commits this branch lacks; pull or rebase first",
        ));
    }

    Err(failure(Tool::Git, &args, &output).into())
}

pub async fn existing_pr(dir: &Path, branch: &str) -> Result<Option<PullRequest>, OpError> {
    let args = ["pr", "view", branch, "--json", "url,number,state"];
    let output = run(Tool::Gh, dir, &args, PUBLISH_STEP).await?;

    if !output.success {
        return Ok(None);
    }

    let value: serde_json::Value = serde_json::from_str(&output.stdout)
        .map_err(|error| OpError::rejected(ErrorCode::GitFailed, format!("gh pr view: {error}")))?;

    if value["state"] == "CLOSED" {
        return Ok(None);
    }

    let url = value["url"].as_str().unwrap_or_default().to_owned();
    let number = value["number"].as_u64().unwrap_or_default();

    Ok((number > 0).then_some(PullRequest { url, number }))
}

pub async fn open_pr(
    dir: &Path,
    branch: &str,
    base: &str,
    title: &str,
    body: &str,
) -> Result<PullRequest, OpError> {
    let args = [
        "pr", "create", "--head", branch, "--base", base, "--title", title, "--body", body,
    ];

    run_ok(Tool::Gh, dir, &args, PUBLISH_STEP).await?;

    existing_pr(dir, branch)
        .await?
        .ok_or_else(|| OpError::rejected(ErrorCode::GitFailed, "gh made the PR but cannot find it"))
}

#[cfg(test)]
mod tests {
    use super::template;

    #[test]
    fn template_lists_each_changed_path_under_the_title() {
        let porcelain = " M src/app.ts\n?? notes.md\nR  old.rs -> new.rs";

        assert_eq!(
            template("Fix the header", porcelain),
            "Fix the header\n\n- src/app.ts\n- notes.md\n- new.rs"
        );
    }
}
