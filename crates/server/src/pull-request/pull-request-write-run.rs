use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};
use tokio::io::AsyncWriteExt;
use tokio::process::ChildStdin;
use tokio::task::JoinHandle;

use crate::git::capped::{Ended, Flow, Limits, run_child};
use crate::git::command::{Tool, ToolError, command};
use crate::git::gh_host_config::ensure_host;
use crate::pull_request::failure::failure;
use crate::pull_request::gh::{refused, tool_failure};
use crate::pull_request::json::unreadable;

/* one review, one call; up to 50 comments */
pub const REVIEW_DEADLINE: Duration = Duration::from_secs(30);
const OUTPUT_CAP: usize = usize::MAX / 2;
const LINE_CAP: usize = 64 * 1024;

type Feeder = JoinHandle<std::io::Result<()>>;

fn feed(pipe: Option<ChildStdin>, body: Option<Vec<u8>>) -> Option<Feeder> {
    let (mut pipe, body) = pipe.zip(body)?;

    Some(tokio::spawn(async move {
        pipe.write_all(&body).await?;
        pipe.shutdown().await
    }))
}

/* fixed argv, no shell; stdin body; no retries */
pub async fn gh_write(
    dir: &Path,
    args: &[&str],
    stdin: Option<Vec<u8>>,
    deadline: Duration,
) -> Result<(), PrFailure> {
    if !dir.is_dir() {
        return Err(unreadable("gh write", "the project folder is missing"));
    }

    ensure_host(Tool::Gh, dir).await.map_err(tool_failure)?;

    let mut cmd = command(Tool::Gh, dir, args);

    if stdin.is_some() {
        cmd.stdin(Stdio::piped());
    }

    let mut child = cmd.spawn().map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            return failure(PrFailureClass::GhMissing);
        }

        unreadable("gh write", error)
    })?;
    let feeder = feed(child.stdin.take(), stdin);
    let limits = Limits {
        max_bytes: OUTPUT_CAP,
        max_line: LINE_CAP,
        timeout: deadline,
    };
    let ended = run_child(child, limits, &mut |_| Flow::Continue).await;

    conclude(dir, ended, feeder).await
}

async fn conclude(
    dir: &Path,
    ended: Result<Ended, ToolError>,
    feeder: Option<Feeder>,
) -> Result<(), PrFailure> {
    match ended {
        Err(ToolError::Missing(_)) => Err(failure(PrFailureClass::GhMissing)),
        Err(ToolError::Timeout(_)) | Ok(Ended::TimedOut) => Err(failure(PrFailureClass::GhTimeout)),
        Err(ToolError::Failed(error)) => Err(unreadable("gh write", error)),
        Ok(Ended::Exited { success: true, .. }) => fed(feeder).await,
        Ok(Ended::Exited { stderr, .. }) => Err(refused(dir, &stderr).await),
        Ok(Ended::Stopped | Ended::ByteCap) => {
            Err(unreadable("gh write", "gh output ended the call early"))
        }
    }
}

/* gh took the call without reading whole body */
async fn fed(feeder: Option<Feeder>) -> Result<(), PrFailure> {
    let Some(feeder) = feeder else {
        return Ok(());
    };

    match feeder.await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => Err(unreadable("gh write stdin", error)),
        Err(error) => Err(unreadable("gh write stdin", error)),
    }
}
