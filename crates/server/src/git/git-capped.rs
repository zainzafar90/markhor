use std::path::Path;
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Child;

pub use crate::git::capped_lines::{Flow, Lines};
use crate::git::command::{Tool, ToolError, kill_group, spawn};
use crate::git::redact::redact;

const READ_CHUNK: usize = 16 * 1024;
const STDERR_KEPT: usize = 4096;

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_bytes: usize,
    pub max_line: usize,
    pub timeout: Duration,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Ended {
    Exited {
        success: bool,
        code: Option<i32>,
        stderr: String,
    },
    /* the sink had enough */
    Stopped,
    ByteCap,
    TimedOut,
}

/* kills the whole group on drop, so a cancelled request stops git */
struct Running {
    child: Child,
    reaped: bool,
}

impl Drop for Running {
    fn drop(&mut self) {
        if !self.reaped {
            kill_group(self.child.id());
        }
    }
}

/* streams stdout lines to the sink; stops git at a cap or the deadline */
pub async fn run_lines(
    tool: Tool,
    dir: &Path,
    args: &[&str],
    limits: Limits,
    sink: &mut impl FnMut(&[u8]) -> Flow,
) -> Result<Ended, ToolError> {
    run_child(spawn(tool, dir, args)?, limits, sink).await
}

pub async fn run_child(
    child: Child,
    limits: Limits,
    sink: &mut impl FnMut(&[u8]) -> Flow,
) -> Result<Ended, ToolError> {
    let mut running = Running {
        child,
        reaped: false,
    };
    let group = running.child.id();
    let stdout = running.child.stdout.take().ok_or_else(pipe_missing)?;
    let stderr = running.child.stderr.take().ok_or_else(pipe_missing)?;
    let streams = both_streams(stdout, stderr, group, limits, sink);

    let Ok((read, stderr)) = tokio::time::timeout(limits.timeout, streams).await else {
        kill_group(group);
        reap(&mut running).await;

        return Ok(Ended::TimedOut);
    };

    match read.map_err(|error| ToolError::Failed(format!("cannot read git output: {error}")))? {
        Some(cut) => {
            reap(&mut running).await;

            Ok(cut)
        }
        None => {
            let status = running.child.wait().await;

            running.reaped = true;

            let status = status
                .map_err(|error| ToolError::Failed(format!("git did not finish: {error}")))?;

            Ok(Ended::Exited {
                success: status.success(),
                code: status.code(),
                stderr,
            })
        }
    }
}

/* after a kill, stderr is not awaited: a missed grandchild could hold it */
async fn both_streams(
    stdout: impl AsyncRead + Unpin,
    stderr: impl AsyncRead + Unpin,
    group: Option<u32>,
    limits: Limits,
    sink: &mut impl FnMut(&[u8]) -> Flow,
) -> (std::io::Result<Option<Ended>>, String) {
    let mut err = std::pin::pin!(drain(stderr));
    let mut out = std::pin::pin!(read_stdout(stdout, group, limits, sink));
    let mut err_text = None;
    let read = loop {
        tokio::select! {
            read = &mut out => break read,
            text = &mut err, if err_text.is_none() => err_text = Some(text),
        }
    };

    match (&read, err_text) {
        (Ok(None), None) => (read, err.await),
        (_, text) => (read, text.unwrap_or_default()),
    }
}

fn pipe_missing() -> ToolError {
    ToolError::Failed("git output pipe missing".to_owned())
}

async fn reap(running: &mut Running) {
    let _ = running.child.wait().await;
    running.reaped = true;
}

async fn read_stdout(
    mut stdout: impl AsyncRead + Unpin,
    group: Option<u32>,
    limits: Limits,
    sink: &mut impl FnMut(&[u8]) -> Flow,
) -> std::io::Result<Option<Ended>> {
    let mut lines = Lines::new(limits.max_line);
    let mut buffer = vec![0u8; READ_CHUNK];
    let mut total = 0;

    loop {
        let count = stdout.read(&mut buffer).await?;

        if count == 0 {
            lines.finish(sink);

            return Ok(None);
        }

        let take = count.min(limits.max_bytes - total);

        total += take;

        if lines.feed(&buffer[..take], sink) == Flow::Stop {
            kill_group(group);

            return Ok(Some(Ended::Stopped));
        }

        if take < count {
            kill_group(group);

            return Ok(Some(Ended::ByteCap));
        }
    }
}

/* keeps the first bytes; reads on so git never blocks */
async fn drain(mut stderr: impl AsyncRead + Unpin) -> String {
    let mut kept = Vec::new();
    let mut buffer = [0u8; 1024];

    while let Ok(count) = stderr.read(&mut buffer).await {
        if count == 0 {
            break;
        }

        let room = STDERR_KEPT.saturating_sub(kept.len());

        kept.extend_from_slice(&buffer[..count.min(room)]);
    }

    redact(String::from_utf8_lossy(&kept).trim())
}

#[cfg(test)]
#[path = "git-capped-tests.rs"]
mod tests;
