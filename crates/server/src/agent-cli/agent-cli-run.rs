use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::time::{Instant, sleep_until};

use crate::agent_cli::watch::{finish, spawn};
use crate::process::group_run::group_command;

const DRAIN_AFTER_EXIT: Duration = Duration::from_millis(500);
const CHUNK: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stream {
    Out,
    Err,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    Exited(Option<i32>),
    TimedOut,
}

/* own group, fixed argv, no shell */
fn command(program: &Path, args: &[&str], env: &[(&str, &Path)]) -> Command {
    let mut command = group_command(program);

    for (key, value) in env {
        command.env(key, value);
    }

    command
        .args(args)
        .env("NO_COLOR", "1")
        .env("TERM", "dumb")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    command
}

/* env: an account's folder variable, nothing else */
pub async fn run_streaming(
    program: &Path,
    args: &[&str],
    env: &[(&str, &Path)],
    limit: Duration,
    watched: bool,
    on_start: impl AsyncFnOnce(u32) -> Result<(), String>,
    mut on_chunk: impl FnMut(Stream, &[u8]),
) -> Result<Ended, String> {
    let deadline = Instant::now() + limit;
    let mut command = command(program, args, env);
    let (mut child, watchdog) = spawn(&mut command, watched, deadline.into_std(), on_start)
        .await
        .map_err(|error| format!("cannot start {}: {error}", program.display()))?;
    let group = watchdog
        .as_ref()
        .and_then(tokio::process::Child::id)
        .or_else(|| child.id());

    let (mut out, mut err) = match (child.stdout.take(), child.stderr.take()) {
        (Some(out), Some(err)) => (out, err),
        _ => return Err("the command's pipes are missing".to_owned()),
    };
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
            /* ready output beats the drain timer */
            biased;
            () = sleep_until(deadline) => break Ended::TimedOut,
            read = out.read(&mut out_buf), if out_open => {
                match read.map_err(|error| format!("cannot read output: {error}"))? {
                    0 => out_open = false,
                    count => on_chunk(Stream::Out, &out_buf[..count]),
                }
            }
            read = err.read(&mut err_buf), if err_open => {
                match read.map_err(|error| format!("cannot read output: {error}"))? {
                    0 => err_open = false,
                    count => on_chunk(Stream::Err, &err_buf[..count]),
                }
            }
            status = child.wait(), if exit.is_none() => {
                let status = status.map_err(|error| format!("cannot wait: {error}"))?;

                exit = Some(status.code());
                drain_until = Some(Instant::now() + DRAIN_AFTER_EXIT);
            }
            () = sleep_until(drain_until.unwrap_or(deadline)), if drain_until.is_some() => {
                /* descendants may hold the pipe open */
                break Ended::Exited(exit.flatten());
            }
        }
    };

    finish(&mut child, watchdog, group).await?;

    Ok(ended)
}

pub struct Captured {
    pub ended: Ended,
    pub text: String,
}

/* env: an account's folder variable, nothing else */
pub async fn run_capped(
    program: &Path,
    args: &[&str],
    env: &[(&str, &Path)],
    limit: Duration,
    cap: usize,
) -> Result<Captured, String> {
    let mut kept: Vec<u8> = Vec::new();
    let ended = run_streaming(
        program,
        args,
        env,
        limit,
        false,
        async |_| Ok(()),
        |_, chunk| {
            let room = cap.saturating_sub(kept.len());

            kept.extend_from_slice(&chunk[..chunk.len().min(room)]);
        },
    )
    .await?;

    Ok(Captured {
        ended,
        text: String::from_utf8_lossy(&kept).into_owned(),
    })
}

#[cfg(test)]
#[path = "agent-cli-run-tests.rs"]
mod tests;
