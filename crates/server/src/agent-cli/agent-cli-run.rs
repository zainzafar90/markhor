use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::time::{Instant, sleep_until, timeout};

use crate::scripts::process::end_group;

const DRAIN_AFTER_EXIT: Duration = Duration::from_millis(500);
const REAP_LIMIT: Duration = Duration::from_secs(2);
const CHUNK: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    Exited(Option<i32>),
    TimedOut,
}

/* own process group, fixed argv, no shell, stdin closed */
fn command(program: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(program);

    command
        .args(args)
        .env("NO_COLOR", "1")
        .env("TERM", "dumb")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .kill_on_drop(true);

    command
}

/* every chunk of stdout and stderr goes to on_chunk as it arrives */
pub async fn run_streaming(
    program: &Path,
    args: &[&str],
    limit: Duration,
    mut on_chunk: impl FnMut(&[u8]),
) -> Result<Ended, String> {
    let mut child = command(program, args)
        .spawn()
        .map_err(|error| format!("cannot start {}: {error}", program.display()))?;
    let group = child.id();
    let (mut out, mut err) = match (child.stdout.take(), child.stderr.take()) {
        (Some(out), Some(err)) => (out, err),
        _ => return Err("the command's pipes are missing".to_owned()),
    };
    let deadline = Instant::now() + limit;
    let mut drain_until: Option<Instant> = None;
    let (mut out_open, mut err_open) = (true, true);
    let mut exit: Option<Option<i32>> = None;
    let (mut out_buf, mut err_buf) = ([0u8; CHUNK], [0u8; CHUNK]);

    let ended = loop {
        if let Some(code) = exit
            && !out_open
            && !err_open
        {
            break Ended::Exited(code);
        }

        tokio::select! {
            () = sleep_until(deadline) => break Ended::TimedOut,
            read = out.read(&mut out_buf), if out_open => {
                match read.map_err(|error| format!("cannot read output: {error}"))? {
                    0 => out_open = false,
                    count => on_chunk(&out_buf[..count]),
                }
            }
            read = err.read(&mut err_buf), if err_open => {
                match read.map_err(|error| format!("cannot read output: {error}"))? {
                    0 => err_open = false,
                    count => on_chunk(&err_buf[..count]),
                }
            }
            status = child.wait(), if exit.is_none() => {
                let status = status.map_err(|error| format!("cannot wait: {error}"))?;

                exit = Some(status.code());
                drain_until = Some(Instant::now() + DRAIN_AFTER_EXIT);
            }
            () = sleep_until(drain_until.unwrap_or(deadline)), if drain_until.is_some() => {
                /* a descendant holds the pipe open */
                break Ended::Exited(exit.flatten());
            }
        }
    };

    end_group(group).await?;

    if timeout(REAP_LIMIT, child.wait()).await.is_err() {
        return Err(format!("{} could not be reaped", program.display()));
    }

    Ok(ended)
}

pub struct Captured {
    pub ended: Ended,
    pub text: String,
}

/* at most cap bytes are kept; the rest is read and dropped */
pub async fn run_capped(
    program: &Path,
    args: &[&str],
    limit: Duration,
    cap: usize,
) -> Result<Captured, String> {
    let mut kept: Vec<u8> = Vec::new();
    let ended = run_streaming(program, args, limit, |chunk| {
        let room = cap.saturating_sub(kept.len());

        kept.extend_from_slice(&chunk[..chunk.len().min(room)]);
    })
    .await?;

    Ok(Captured {
        ended,
        text: String::from_utf8_lossy(&kept).into_owned(),
    })
}

#[cfg(test)]
#[path = "agent-cli-run-tests.rs"]
mod tests;
