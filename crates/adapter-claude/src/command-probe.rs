use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use markhor_contract::adapter::ProbeError;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{ChildStdin, ChildStdout, Command};
use tokio::time::timeout;

use super::initialize_line;
use crate::group::ProcessGroup;
use crate::launch::NESTED_MARKERS;
use crate::refresh_lock::RefreshLock;

const PROBE_LIMIT: Duration = Duration::from_secs(4);
const ARGS: [&str; 8] = [
    "-p",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--verbose",
    "--settings",
    r#"{"disableAllHooks":true}"#,
];

pub type Parse<T> = fn(&str) -> Option<Result<T, String>>;

pub(super) async fn ask<T>(
    binary: PathBuf,
    cwd: PathBuf,
    refresh: RefreshLock,
    parse: Parse<T>,
) -> Result<T, ProbeError> {
    let mut command = Command::new(&binary);

    command
        .args(ARGS)
        .current_dir(&cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true);

    for marker in NESTED_MARKERS {
        command.env_remove(marker);
    }

    let mut child = command
        .spawn()
        .map_err(|error| failed("cannot start claude", error))?;
    /* dropping it kills the whole group */
    let group = child.id().map(ProcessGroup::from_leader).transpose();
    let mut stdin = child.stdin.take();
    let mut stdout = child.stdout.take();
    let answer = match (&group, stdin.as_mut(), stdout.as_mut()) {
        (Ok(Some(_)), Some(stdin), Some(stdout)) => {
            match timeout(PROBE_LIMIT, exchange(stdin, stdout, parse)).await {
                Ok(answer) => answer,
                Err(_) => Err(ProbeError::Failed(
                    "claude did not answer the handshake".into(),
                )),
            }
        }
        (Ok(Some(_)), _, _) => Err(ProbeError::Failed("claude has no pipes".into())),
        _ => Err(ProbeError::Failed(
            "claude probe has no process group".into(),
        )),
    };

    refresh.settle().await;

    if let Ok(Some(group)) = &group {
        group.kill();
    } else if let Err(error) = child.start_kill() {
        tracing::warn!(%error, "could not stop unowned claude probe");
    }

    /* reply releases admission only after native cleanup */
    child
        .wait()
        .await
        .map_err(|error| failed("cannot reap claude probe", error))?;

    if let Ok(Some(group)) = group {
        group.release();
    }

    answer
}

async fn exchange<T>(
    stdin: &mut ChildStdin,
    stdout: &mut ChildStdout,
    parse: Parse<T>,
) -> Result<T, ProbeError> {
    stdin
        .write_all(format!("{}\n", initialize_line()).as_bytes())
        .await
        .map_err(|error| failed("cannot write to claude", error))?;

    let mut lines = BufReader::new(stdout).lines();

    while let Some(line) = lines
        .next_line()
        .await
        .map_err(|error| failed("cannot read claude", error))?
    {
        if let Some(answer) = parse(&line) {
            return answer.map_err(ProbeError::Failed);
        }
    }

    Err(ProbeError::Failed("claude exited before answering".into()))
}

fn failed(what: &str, error: std::io::Error) -> ProbeError {
    ProbeError::Failed(format!("{what}: {error}"))
}

#[cfg(test)]
#[path = "command-probe-refresh-tests.rs"]
mod tests;
