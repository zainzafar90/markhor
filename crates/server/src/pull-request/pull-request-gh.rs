use std::path::Path;
use std::time::Duration;

use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};
use markhor_contract::usage_limits::rfc3339_from_unix;

use crate::git::capped::{Ended, Flow, Limits, run_lines};
use crate::git::command::{Tool, ToolError};
use crate::pull_request::failure::{classify, failure};
use crate::pull_request::json::unreadable;

/* one deadline for every gh read */
pub const GH_DEADLINE: Duration = Duration::from_secs(15);
pub const JSON_CAP: usize = 4 * 1024 * 1024;
const RATE_CAP: usize = 64 * 1024;

pub fn limits(max_bytes: usize) -> Limits {
    Limits {
        max_bytes,
        max_line: max_bytes,
        timeout: GH_DEADLINE,
    }
}

pub async fn stream(
    dir: &Path,
    args: &[&str],
    limits: Limits,
    sink: &mut impl FnMut(&[u8]) -> Flow,
) -> Result<bool, PrFailure> {
    match stream_refusal(dir, args, limits, sink).await? {
        Ok(capped) => Ok(capped),
        Err(stderr) => Err(refused(dir, &stderr).await),
    }
}

/* a refusal hands stderr back to the caller */
pub async fn stream_refusal(
    dir: &Path,
    args: &[&str],
    limits: Limits,
    sink: &mut impl FnMut(&[u8]) -> Flow,
) -> Result<Result<bool, String>, PrFailure> {
    match run_lines(Tool::Gh, dir, args, limits, sink).await {
        Err(error) => Err(tool_failure(error)),
        Ok(Ended::TimedOut) => Err(failure(PrFailureClass::GhTimeout)),
        Ok(Ended::ByteCap) => Ok(Ok(true)),
        Ok(Ended::Stopped) => Ok(Ok(false)),
        Ok(Ended::Exited { success: true, .. }) => Ok(Ok(false)),
        Ok(Ended::Exited { stderr, .. }) => Ok(Err(stderr)),
    }
}

pub fn tool_failure(error: ToolError) -> PrFailure {
    match error {
        ToolError::Missing(_) => failure(PrFailureClass::GhMissing),
        ToolError::Timeout(_) => failure(PrFailureClass::GhTimeout),
        ToolError::Failed(error) => unreadable("gh", error),
    }
}

pub async fn read_text(dir: &Path, args: &[&str], max_bytes: usize) -> Result<String, PrFailure> {
    let mut out = Vec::new();
    let capped = stream(dir, args, limits(max_bytes), &mut |line| {
        out.extend_from_slice(line);
        out.push(b'\n');

        Flow::Continue
    })
    .await?;

    if capped {
        return Err(unreadable("gh", "output is over the size cap"));
    }

    Ok(String::from_utf8_lossy(&out).into_owned())
}

pub async fn refused(dir: &Path, stderr: &str) -> PrFailure {
    let class = classify(stderr);

    tracing::info!(?class, "gh refused a pull request read");

    if class != PrFailureClass::GhRateLimited {
        return failure(class);
    }

    let graphql = stderr.to_lowercase().contains("graphql");

    PrFailure {
        class,
        reset_at: reset_at(dir, graphql).await,
    }
}

async fn reset_at(dir: &Path, graphql: bool) -> Option<String> {
    let mut out = Vec::new();
    let args = ["api", "rate_limit"];
    let mut sink = |line: &[u8]| {
        out.extend_from_slice(line);

        Flow::Continue
    };
    let ended = run_lines(Tool::Gh, dir, &args, limits(RATE_CAP), &mut sink)
        .await
        .ok()?;

    if !matches!(ended, Ended::Exited { success: true, .. }) {
        return None;
    }

    let value: serde_json::Value = serde_json::from_slice(&out).ok()?;
    let resource = if graphql { "graphql" } else { "core" };
    let epoch = value["resources"][resource]["reset"].as_i64()?;

    rfc3339_from_unix(epoch)
}
