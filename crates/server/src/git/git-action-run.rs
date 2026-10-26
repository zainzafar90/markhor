use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::git::command::{PUBLISH_STEP, READ_STEP, Tool, ToolOutput, run};
use crate::git::failure::{Failure, classify, refusal, tail};
use crate::git::gh::gh_signed_out;
use crate::op_error::OpError;

const COMMIT_HOOKS: &[&str] = &["pre-commit", "commit-msg", "prepare-commit-msg"];
const PUSH_HOOKS: &[&str] = &["pre-push"];
const GH_LOGGED_OUT: &[&str] = &["gh auth login", "not logged in", "http 401"];

/* a write step: nonzero exit becomes a classified refusal */
pub async fn step(tool: Tool, dir: &Path, args: &[&str]) -> Result<ToolOutput, OpError> {
    let output = run(tool, dir, args, PUBLISH_STEP).await?;

    if output.success {
        return Ok(output);
    }

    Err(refuse(tool, dir, args, &output).await)
}

pub async fn git_step(dir: &Path, args: &[&str]) -> Result<ToolOutput, OpError> {
    step(Tool::Git, dir, args).await
}

pub fn verb_of<'a>(args: &[&'a str]) -> &'a str {
    args.iter()
        .find(|arg| !arg.starts_with('-'))
        .copied()
        .unwrap_or("")
}

pub async fn refuse(tool: Tool, dir: &Path, args: &[&str], output: &ToolOutput) -> OpError {
    let verb = verb_of(args);
    let text = format!("{}\n{}", output.stdout, output.stderr);
    let detail = tail(&output.stdout, &output.stderr);

    if tool == Tool::Gh {
        return gh_refusal(verb, &text, detail);
    }

    let hook_ran = match hook_installed(dir, verb).await {
        Ok(hook) => hook,
        Err(error) => {
            let detail = match &error {
                OpError::Rejected {
                    detail: Some(lookup),
                    ..
                } => tail(&detail, lookup),
                _ => detail,
            };

            return error.with_detail(detail);
        }
    };

    refusal("git", verb, classify(verb, &text, hook_ran), detail)
}

fn gh_refusal(verb: &str, text: &str, detail: String) -> OpError {
    let lower = text.to_lowercase();

    if GH_LOGGED_OUT.iter().any(|needle| lower.contains(needle)) {
        return gh_signed_out();
    }

    refusal("gh", verb, Failure::Other, detail)
}

async fn hook_installed(dir: &Path, verb: &str) -> Result<bool, OpError> {
    let names = match verb {
        "commit" => COMMIT_HOOKS,
        "push" => PUSH_HOOKS,
        _ => return Ok(false),
    };

    for name in names {
        if is_executable(&hook_path(dir, name).await?)? {
            return Ok(true);
        }
    }

    Ok(false)
}

async fn hook_path(dir: &Path, name: &str) -> Result<PathBuf, OpError> {
    let path = format!("hooks/{name}");
    let args = ["rev-parse", "--git-path", &path];

    let output = run(Tool::Git, dir, &args, READ_STEP).await?;

    if !output.success || output.stdout.trim().is_empty() {
        return Err(OpError::rejected(
            zenro_contract::reply::ErrorCode::GitFailed,
            "git rev-parse could not resolve the hook path",
        )
        .with_detail(tail(&output.stdout, &output.stderr)));
    }

    Ok(dir.join(output.stdout.trim()))
}

fn is_executable(path: &Path) -> Result<bool, OpError> {
    match std::fs::metadata(path) {
        Ok(meta) => Ok(meta.is_file() && meta.permissions().mode() & 0o111 != 0),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(OpError::rejected(
            zenro_contract::reply::ErrorCode::GitFailed,
            format!("cannot inspect git hook: {error}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_failed_hook_lookup_is_reported_instead_of_reading_as_no_hook() {
        let dir = tempfile::tempdir().unwrap();
        let output = ToolOutput {
            success: false,
            code: Some(1),
            stdout: "lint failed".to_owned(),
            stderr: String::new(),
        };
        let error = refuse(Tool::Git, dir.path(), &["commit"], &output).await;

        assert!(error.to_string().contains("rev-parse"), "{error}");
        assert!(!error.to_string().contains("fatal:"), "{error}");

        let OpError::Rejected {
            detail: Some(detail),
            ..
        } = error
        else {
            panic!("the lookup and command failures need detail");
        };

        assert!(detail.contains("lint failed"), "{detail}");
        assert!(detail.contains("not a git repository"), "{detail}");
    }
}
