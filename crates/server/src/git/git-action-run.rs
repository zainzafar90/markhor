use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use zenro_contract::reply::ErrorCode;

use crate::git::command::{PUBLISH_STEP, READ_STEP, Tool, ToolOutput, run};
use crate::git::failure::{Failure, classify, refusal, tail};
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

    let hook_ran = hook_installed(dir, verb).await;

    refusal("git", verb, classify(verb, &text, hook_ran), detail)
}

fn gh_refusal(verb: &str, text: &str, detail: String) -> OpError {
    let lower = text.to_lowercase();

    if GH_LOGGED_OUT.iter().any(|needle| lower.contains(needle)) {
        return OpError::rejected(
            ErrorCode::GhLoggedOut,
            "gh is not logged in on this server; run gh auth login there",
        );
    }

    refusal("gh", verb, Failure::Other, detail)
}

async fn hook_installed(dir: &Path, verb: &str) -> bool {
    let names = match verb {
        "commit" => COMMIT_HOOKS,
        "push" => PUSH_HOOKS,
        _ => return false,
    };

    for name in names {
        if is_executable(&hook_path(dir, name).await) {
            return true;
        }
    }

    false
}

async fn hook_path(dir: &Path, name: &str) -> PathBuf {
    let path = format!("hooks/{name}");
    let args = ["rev-parse", "--git-path", &path];

    match run(Tool::Git, dir, &args, READ_STEP).await {
        Ok(output) if output.success => dir.join(output.stdout.trim()),
        _ => PathBuf::new(),
    }
}

fn is_executable(path: &Path) -> bool {
    std::fs::metadata(path)
        .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}
