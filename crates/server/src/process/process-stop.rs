use std::io;
use std::time::{Duration, Instant};

use crate::process::marker::read_start_marker;

const TERM_GRACE: Duration = Duration::from_secs(3);
const POLL: Duration = Duration::from_millis(50);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leftover {
    Gone,
    Reused,
    Terminated,
    Killed,
}

/* only a verified group is signalled */
pub fn stop_leftover(group: u32, marker: &str) -> Result<Leftover, String> {
    let pgid = libc::pid_t::try_from(group)
        .ok()
        .filter(|pgid| *pgid > 1)
        .ok_or_else(|| format!("process group {group} is not a valid group"))?;

    let Some(current) = read_start_marker(group)? else {
        return Ok(Leftover::Gone);
    };

    if current != marker {
        return Ok(Leftover::Reused);
    }

    if !signal_group(pgid, libc::SIGTERM)? {
        return Ok(Leftover::Gone);
    }

    let deadline = Instant::now() + TERM_GRACE;

    while Instant::now() < deadline {
        if !signal_group(pgid, 0)? {
            return Ok(Leftover::Terminated);
        }

        std::thread::sleep(POLL);
    }

    signal_group(pgid, libc::SIGKILL)?;

    Ok(Leftover::Killed)
}

/* false: no process is left in the group */
fn signal_group(pgid: libc::pid_t, signal: libc::c_int) -> Result<bool, String> {
    /* SAFETY: pgid is checked above 1 */
    let sent = unsafe { libc::killpg(pgid, signal) };

    if sent == 0 {
        return Ok(true);
    }

    let error = io::Error::last_os_error();

    match error.raw_os_error() {
        Some(libc::ESRCH) => Ok(false),
        _ => Err(format!("signal {signal} to group {pgid} failed: {error}")),
    }
}
