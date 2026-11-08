use std::collections::HashSet;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use crate::git::command::{Tool, ToolError, ToolOutput, command, spawn_in, verb_of};
use crate::git::redact::redact;
use crate::git::wait::wait_bounded;

/* what git's own trace says about the hooks it ran */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HookExit {
    Failed,
    Passed,
    Unknown,
}

/* git run with its hook trace; trace lines never reach stderr */
pub async fn run_git_traced(
    dir: &Path,
    args: &[&str],
    timeout: Duration,
) -> Result<(ToolOutput, HookExit), ToolError> {
    let mut traced = command(Tool::Git, dir, args);

    /* fd 2: the trace shares the stderr pipe */
    traced.env("GIT_TRACE2_EVENT", "2");

    let child = spawn_in(Tool::Git, dir, traced)?;
    let label = format!("git {}", verb_of(args));
    let output = wait_bounded(child, timeout, &label).await?;
    let raw = String::from_utf8_lossy(&output.stderr);
    let (stderr, hook) = split_trace(&raw);

    Ok((
        ToolOutput {
            success: output.status.success(),
            code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: redact(stderr.trim()),
        },
        hook,
    ))
}

/* a hook that started and never exited 0 failed */
pub fn split_trace(stderr: &str) -> (String, HookExit) {
    let mut text = Vec::new();
    let mut traced = false;
    let mut started = HashSet::new();
    let mut passed = HashSet::new();

    for line in stderr.lines() {
        let Some(event) = trace_event(line) else {
            text.push(line);
            continue;
        };

        traced = true;

        /* nested git calls from a hook carry a longer sid */
        if event["sid"].as_str().is_none_or(|sid| sid.contains('/')) {
            continue;
        }

        let id = event["child_id"].as_u64();

        match (event["event"].as_str(), id) {
            (Some("child_start"), Some(id)) if event["child_class"] == "hook" => {
                started.insert(id);
            }
            (Some("child_exit"), Some(id)) if event["code"] == 0 => {
                passed.insert(id);
            }
            _ => {}
        }
    }

    let hook = match (traced, started.is_subset(&passed)) {
        (false, _) => HookExit::Unknown,
        (true, true) => HookExit::Passed,
        (true, false) => HookExit::Failed,
    };

    (text.join("\n"), hook)
}

fn trace_event(line: &str) -> Option<Value> {
    if !line.starts_with("{\"event\":") {
        return None;
    }

    serde_json::from_str(line).ok()
}

#[cfg(test)]
#[path = "git-hook-trace-tests.rs"]
mod tests;
