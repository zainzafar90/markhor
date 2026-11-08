use std::process::{Command as StdCommand, Stdio};
use std::time::Duration;

use tokio::process::Command;

use crate::process::group_run::group_std;
use crate::process::stop::{end_group, group_alive, signal_group};
use crate::terminal::track::{TrackedGroup, still_ours};

const PS_DEADLINE: Duration = Duration::from_secs(2);

/* name from openpty, never client-chosen */
fn plain_tty(name: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || c == '/';

    !name.is_empty() && name.len() <= 32 && !name.contains("..") && name.chars().all(allowed)
}

fn ps_groups(tty: &str) -> StdCommand {
    let mut command = group_std("ps");

    command
        .args(["-t", tty, "-o", "pgid="])
        .stderr(Stdio::null());

    command
}

pub async fn attached_groups(tty: &str) -> Result<Vec<u32>, String> {
    if !plain_tty(tty) {
        return Err(format!("{tty:.32} is not a terminal name"));
    }

    let mut ps = Command::from(ps_groups(tty));

    ps.kill_on_drop(true);

    let output = tokio::time::timeout(PS_DEADLINE, ps.output())
        .await
        .map_err(|_| "ps did not answer in time".to_owned())?
        .map_err(|error| format!("cannot run ps: {error}"))?;

    Ok(parse_groups(&output.stdout))
}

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
/* jobs are shell children; prompt helpers are orphans */
pub async fn has_shell_jobs(tty: &str, shell: u32) -> Result<bool, String> {
    if !plain_tty(tty) {
        return Err(format!("{tty:.32} is not a terminal name"));
    }

    let mut ps = group_std("ps");

    ps.args(["-t", tty, "-o", "ppid=,pgid="])
        .stderr(Stdio::null());

    let mut ps = Command::from(ps);

    ps.kill_on_drop(true);

    let output = tokio::time::timeout(PS_DEADLINE, ps.output())
        .await
        .map_err(|_| "ps did not answer in time".to_owned())?
        .map_err(|error| format!("cannot run ps: {error}"))?;

    Ok(shell_job(&output.stdout, shell))
}

fn shell_job(stdout: &[u8], shell: u32) -> bool {
    String::from_utf8_lossy(stdout)
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace().map(str::parse::<u32>);

            Some((words.next()?.ok()?, words.next()?.ok()?))
        })
        .any(|(parent, group)| parent == shell && group != shell)
}

/* Drop has no runtime */
pub fn attached_groups_now(tty: &str) -> Result<Vec<u32>, String> {
    if !plain_tty(tty) {
        return Err(format!("{tty:.32} is not a terminal name"));
    }

    let output = ps_groups(tty)
        .output()
        .map_err(|error| format!("cannot run ps: {error}"))?;

    Ok(parse_groups(&output.stdout))
}

pub async fn end_terminal(group: u32, tty: &str, tracked: &[TrackedGroup]) -> Result<(), String> {
    let mut groups = attached_groups(tty).await.unwrap_or_else(|error| {
        tracing::warn!(group, %error, "terminal jobs not listed; ending the shell group only");

        Vec::new()
    });

    groups.push(group);
    groups.extend(still_ours(tracked).await.into_iter().filter(|g| *g > 1));
    groups.sort_unstable();
    groups.dedup();

    futures::future::join_all(groups.into_iter().map(end_one))
        .await
        .into_iter()
        .collect::<Result<(), String>>()
}

/* zombies make EPERM mean gone */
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
