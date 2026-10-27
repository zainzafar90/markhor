use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use tokio::time::{Instant, sleep_until, timeout};

use crate::agent_cli::watch::watched as watched_command;
use crate::process::group_run::group_command;
use crate::process::stop::end_group;

const DRAIN_AFTER_EXIT: Duration = Duration::from_millis(500);
const REAP_LIMIT: Duration = Duration::from_secs(2);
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
fn command(program: &Path, args: &[&str], env: &[(&str, &Path)], watched: bool) -> Command {
    let mut command = match watched {
        true => watched_command(program, args),
        false => group_command(program),
    };

    for (key, value) in env {
        command.env(key, value);
    }

    if !watched {
        command.args(args);
    }

    command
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
    let mut child = command(program, args, env, watched)
        .spawn()
        .map_err(|error| format!("cannot start {}: {error}", program.display()))?;
    let group = child.id();
    /* held to the end: closing it is how a dead parent is noticed */
    let mut parent_life = child.stdin.take();

    /* owned before it runs; an unowned group is ended, never left running */
    if let Some(id) = group
        && let Err(why) = start_watched(id, &mut parent_life, on_start).await
    {
        end_group(group).await?;

        return Err(why);
    }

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

    /* a finished command needs no watching: its watchdog stands down first */
    if let Some(stdin) = parent_life.as_mut() {
        let _ = stdin.write_all(b"done\n").await;
    }

    drop(parent_life);
    end_group(group).await?;

    if timeout(REAP_LIMIT, child.wait()).await.is_err() {
        return Err(format!("{} could not be reaped", program.display()));
    }

    Ok(ended)
}

/* the watchdog holds the command back until the group is recorded */
async fn start_watched(
    group: u32,
    stdin: &mut Option<tokio::process::ChildStdin>,
    on_start: impl AsyncFnOnce(u32) -> Result<(), String>,
) -> Result<(), String> {
    on_start(group).await?;

    if let Some(stdin) = stdin.as_mut() {
        stdin
            .write_all(b"go\n")
            .await
            .map_err(|error| format!("cannot release the command: {error}"))?;
    }

    Ok(())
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
