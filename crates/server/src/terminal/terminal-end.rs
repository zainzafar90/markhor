use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

use crate::process::stop::{group_alive, signal_group};
use crate::scripts::process::end_group;

const PS_DEADLINE: Duration = Duration::from_secs(2);

/* a name from openpty, never one a client chose */
fn plain_tty(name: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '/';

    !name.is_empty() && name.len() <= 32 && !name.contains("..") && name.chars().all(allowed)
}

/* job control puts background jobs in groups of their own */
pub async fn attached_groups(tty: &str) -> Result<Vec<u32>, String> {
    if !plain_tty(tty) {
        return Err(format!("{tty:.32} is not a terminal name"));
    }

    let run = Command::new("ps")
        .args(["-t", tty, "-o", "pgid="])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output();
    let output = tokio::time::timeout(PS_DEADLINE, run)
        .await
        .map_err(|_| "ps did not answer in time".to_owned())?
        .map_err(|error| format!("cannot run ps: {error}"))?;

    Ok(parse_groups(&output.stdout))
}

/* group ids from ps, minus ours and the system's */
fn parse_groups(stdout: &[u8]) -> Vec<u32> {
    /* SAFETY: reads our own group */
    let ours = unsafe { libc::getpgrp() };
    let mut groups: Vec<u32> = String::from_utf8_lossy(stdout)
        .split_whitespace()
        .filter_map(|word| word.parse::<u32>().ok())
        .filter(|group| *group > 1 && libc::pid_t::try_from(*group).ok() != Some(ours))
        .collect();

    groups.sort_unstable();
    groups.dedup();

    groups
}

/* for Drop: no runtime may be left to run the async one */
pub fn attached_groups_now(tty: &str) -> Result<Vec<u32>, String> {
    if !plain_tty(tty) {
        return Err(format!("{tty:.32} is not a terminal name"));
    }

    let output = std::process::Command::new("ps")
        .args(["-t", tty, "-o", "pgid="])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|error| format!("cannot run ps: {error}"))?;

    Ok(parse_groups(&output.stdout))
}

/* hang up, then TERM, a grace and KILL, every group on the terminal */
pub async fn end_terminal(group: u32, tty: &str) -> Result<(), String> {
    let mut groups = attached_groups(tty).await.unwrap_or_else(|error| {
        tracing::warn!(group, %error, "terminal jobs not listed; ending the shell group only");

        Vec::new()
    });

    if !groups.contains(&group) {
        groups.push(group);
    }

    futures::future::join_all(groups.into_iter().map(end_one))
        .await
        .into_iter()
        .collect::<Result<(), String>>()
}

/* a group left holding zombies answers EPERM: it is gone */
async fn end_one(group: u32) -> Result<(), String> {
    let pgid = libc::pid_t::try_from(group).map_err(|error| error.to_string())?;
    let ended = match signal_group(pgid, libc::SIGHUP) {
        Ok(_) => end_group(Some(group)).await,
        Err(error) => Err(error),
    };

    match ended {
        Err(_) if !group_alive(pgid)? => Ok(()),
        other => other,
    }
}

#[cfg(test)]
#[path = "terminal-end-tests.rs"]
mod tests;
