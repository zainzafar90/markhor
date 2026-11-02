use std::path::Path;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use markhor_contract::adapter::ProbeError;
use tokio::io::{AsyncReadExt, BufReader};
use tokio::process::{Child, ChildStdout, Command};
use tokio::time::timeout;

use crate::group::ProcessGroup;
use crate::model_list_cli::failed;

const REAP_LIMIT: Duration = Duration::from_secs(2);
const OUTPUT_CAP: usize = 64 * 1024;

pub(crate) async fn run_models(
    binary: &Path,
    cwd: &Path,
    limit: Duration,
) -> Result<String, ProbeError> {
    let mut command = Command::new(binary);

    command
        .args(["models", "--standalone"])
        .current_dir(cwd)
        .env("OPENCODE_CLIENT", "markhor")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true);

    let mut child = command
        .spawn()
        .map_err(|error| failed(format!("cannot start opencode models: {error}")))?;
    /* dropping it kills the whole group */
    let group = child.id().map(ProcessGroup::from_leader).transpose();
    let Some(stdout) = child.stdout.take() else {
        return Err(failed("opencode models has no output pipe".to_owned()));
    };
    let ran = timeout(limit, read_and_wait(stdout, &mut child)).await;

    /* the private server may outlive the leader */
    match &group {
        Ok(Some(group)) => group.kill(),
        _ => {
            if let Err(error) = child.start_kill() {
                tracing::warn!(%error, "could not stop unowned opencode models");
            }
        }
    }

    let reaped = timeout(REAP_LIMIT, child.wait()).await.is_ok();

    if let (Ok(Some(group)), true) = (group, reaped) {
        group.release();
    }

    match ran {
        Err(_) => Err(failed(format!(
            "opencode models timed out after {}s",
            limit.as_secs()
        ))),
        Ok(Err(error)) => Err(error),
        Ok(Ok(text)) => Ok(text),
    }
}

/* capped reads end early; exit code is meaningless */
async fn read_and_wait(stdout: ChildStdout, child: &mut Child) -> Result<String, ProbeError> {
    let mut kept = Vec::new();
    let read = BufReader::new(stdout)
        .take(OUTPUT_CAP as u64)
        .read_to_end(&mut kept)
        .await
        .map_err(|error| failed(format!("cannot read opencode models: {error}")))?;

    if read >= OUTPUT_CAP {
        return Ok(whole_lines(&kept));
    }

    let status = child
        .wait()
        .await
        .map_err(|error| failed(format!("cannot wait for opencode models: {error}")))?;

    exit_ok(status)?;

    Ok(String::from_utf8_lossy(&kept).into_owned())
}

/* a cut line could be another model's id */
pub(crate) fn whole_lines(bytes: &[u8]) -> String {
    let end = bytes.iter().rposition(|byte| *byte == b'\n').unwrap_or(0);

    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

fn exit_ok(status: ExitStatus) -> Result<(), ProbeError> {
    if status.success() {
        return Ok(());
    }

    let code = status
        .code()
        .map_or("signal".to_owned(), |code| code.to_string());

    Err(failed(format!("opencode models failed (exit {code})")))
}
