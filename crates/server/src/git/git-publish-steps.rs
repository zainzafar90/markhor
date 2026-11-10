use std::path::Path;

use markhor_contract::reply::ErrorCode;

use crate::git::action_run::{git_step, refuse_with_hook, run_publish};
use crate::git::command::{READ_STEP, Tool, failure, run};
use crate::git::repo::{branch_exists, current_branch, git};
use crate::git::signing::require_signable;
use crate::op_error::OpError;

pub async fn check_out(dir: &Path, branch: &str) -> Result<(), OpError> {
    if current_branch(dir).await?.as_deref() == Some(branch) {
        return Ok(());
    }

    let args: &[&str] = if branch_exists(dir, branch).await? {
        &["checkout", branch]
    } else {
        &["checkout", "-b", branch]
    };

    git_step(dir, args).await?;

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

    require_signable(dir).await?;
    git_step(dir, &["add", "-A"]).await?;
    git_step(dir, &["commit", "-q", "-m", &message]).await?;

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

/* true when something was sent */
pub async fn push(dir: &Path, remote: &str, branch: &str) -> Result<bool, OpError> {
    let args = ["push", "--porcelain", "-u", "--", remote, branch];
    let (output, hook) = run_publish(Tool::Git, dir, &args).await?;

    if output.success {
        return Ok(!output.stdout.contains("[up to date]"));
    }

    Err(refuse_with_hook(Tool::Git, dir, &args, &output, hook).await)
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
