use std::io;
use std::time::{Duration, Instant};

use crate::process::marker::read_start_marker;

const TERM_GRACE: Duration = Duration::from_secs(3);
const POLL: Duration = Duration::from_millis(50);
const KILL_CONFIRM: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leftover {
    Gone,
    Reused,
    Terminated,
    Killed,
    /* members outlive leader or SIGKILL: keep ownership */
    Orphaned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Leader {
    Ours,
    Gone,
    Other,
}

/* only a verified group is signalled */
pub fn stop_leftover(group: u32, marker: &str) -> Result<Leftover, String> {
    let pgid = libc::pid_t::try_from(group)
        .ok()
        .filter(|pgid| *pgid > 1)
        .ok_or_else(|| format!("process group {group} is not a valid group"))?;

    stop_owned(pgid, TERM_GRACE, || leader(group, marker))
}

fn leader(group: u32, marker: &str) -> Result<Leader, String> {
    Ok(match read_start_marker(group)? {
        None => Leader::Gone,
        Some(current) if current == marker => Leader::Ours,
        Some(_) => Leader::Other,
    })
}

/* every signal needs the recorded leader alive */
fn stop_owned(
    pgid: libc::pid_t,
    grace: Duration,
    mut leader: impl FnMut() -> Result<Leader, String>,
) -> Result<Leftover, String> {
    match leader()? {
        Leader::Gone if group_alive(pgid)? => return Ok(Leftover::Orphaned),
        Leader::Gone => return Ok(Leftover::Gone),
        Leader::Other => return Ok(Leftover::Reused),
        Leader::Ours => {}
    }

    if !signal_group(pgid, libc::SIGTERM)? {
        return Ok(Leftover::Gone);
    }

    let deadline = Instant::now() + grace;

    loop {
        match leader()? {
            Leader::Ours => {}
            Leader::Other => return Ok(Leftover::Terminated),
            /* members may outlive leader: group id stays theirs */
            Leader::Gone if !group_alive(pgid)? => return Ok(Leftover::Terminated),
            Leader::Gone => {}
        }

        if Instant::now() >= deadline {
            break;
        }

        std::thread::sleep(POLL);
    }

    if !signal_group(pgid, libc::SIGKILL)? {
        return Ok(Leftover::Terminated);
    }

    match group_ended(pgid, KILL_CONFIRM)? {
        true => Ok(Leftover::Killed),
        false => Ok(Leftover::Orphaned),
    }
}

/* polled: members die at SIGKILL, or are stuck */
fn group_ended(pgid: libc::pid_t, within: Duration) -> Result<bool, String> {
    let deadline = Instant::now() + within;

    while group_alive(pgid)? {
        if Instant::now() >= deadline {
            return Ok(false);
        }

        std::thread::sleep(POLL);
    }

    Ok(true)
}

pub fn group_alive(pgid: libc::pid_t) -> Result<bool, String> {
    /* SAFETY: signal 0 only checks existence */
    if unsafe { libc::killpg(pgid, 0) } == 0 {
        #[cfg(target_os = "linux")]
        return crate::process::group_live::group_alive(pgid);

        #[cfg(not(target_os = "linux"))]
        return Ok(true);
    }

    let error = io::Error::last_os_error();

    match error.raw_os_error() {
        Some(libc::ESRCH) => Ok(false),
        #[cfg(target_os = "macos")]
        Some(libc::EPERM) => Ok(false),
        _ => Err(format!("probe of group {pgid} failed: {error}")),
    }
}

/* false: no process is left in the group */
pub fn signal_group(pgid: libc::pid_t, signal: libc::c_int) -> Result<bool, String> {
    /* SAFETY: pgid is checked above 1 */
    let sent = unsafe { libc::killpg(pgid, signal) };

    if sent == 0 {
        return Ok(true);
    }

    let error = io::Error::last_os_error();

    match error.raw_os_error() {
        Some(libc::ESRCH) => Ok(false),
        /* macOS: a zombie-only group refuses signals */
        #[cfg(target_os = "macos")]
        Some(libc::EPERM) => Ok(false),
        _ => Err(format!("signal {signal} to group {pgid} failed: {error}")),
    }
}

/* background children die with their script */
pub async fn end_group(group: Option<u32>) -> Result<(), String> {
    let pgid = group
        .and_then(|id| libc::pid_t::try_from(id).ok())
        .filter(|id| *id > 1);

    let Some(pgid) = pgid else {
        return Ok(());
    };

    if !group_alive(pgid)? || !signal_group(pgid, libc::SIGTERM)? {
        return Ok(());
    }

    let deadline = tokio::time::Instant::now() + TERM_GRACE;

    while tokio::time::Instant::now() < deadline {
        if !group_alive(pgid)? {
            return Ok(());
        }

        tokio::time::sleep(POLL).await;
    }

    signal_group(pgid, libc::SIGKILL)?;

    let deadline = tokio::time::Instant::now() + TERM_GRACE;

    while group_alive(pgid)? {
        if tokio::time::Instant::now() >= deadline {
            return Err(format!("process group {pgid} did not end after SIGKILL"));
        }

        tokio::time::sleep(POLL).await;
    }

    Ok(())
}

#[cfg(test)]
#[path = "process-stop-tests.rs"]
mod tests;
