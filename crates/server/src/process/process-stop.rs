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
        Leader::Gone => return Ok(Leftover::Gone),
        Leader::Other => return Ok(Leftover::Reused),
        Leader::Ours => {}
    }

    if !signal_group(pgid, libc::SIGTERM)? {
        return Ok(Leftover::Gone);
    }

    let deadline = Instant::now() + grace;

    loop {
        if leader()? != Leader::Ours {
            return Ok(Leftover::Terminated);
        }

        if Instant::now() >= deadline {
            break;
        }

        std::thread::sleep(POLL);
    }

    match signal_group(pgid, libc::SIGKILL)? {
        true => Ok(Leftover::Killed),
        false => Ok(Leftover::Terminated),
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
        _ => Err(format!("signal {signal} to group {pgid} failed: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::process::CommandExt;

    use super::*;

    /* a group that ignores SIGTERM */
    fn stubborn_group() -> (std::process::Child, u32, String) {
        let child = std::process::Command::new("sh")
            .args(["-c", "trap '' TERM; while :; do sleep 1; done"])
            .process_group(0)
            .spawn()
            .unwrap();
        let pid = child.id();

        std::thread::sleep(Duration::from_millis(100));

        let marker = read_start_marker(pid).unwrap().unwrap();

        (child, pid, marker)
    }

    #[test]
    fn a_group_replaced_during_the_grace_is_never_killed() {
        let (mut child, pid, marker) = stubborn_group();
        let mut checks = 0;

        let stopped = stop_owned(pid as libc::pid_t, Duration::from_millis(300), || {
            checks += 1;

            match checks {
                1 => leader(pid, &marker),
                _ => leader(pid, "a replacement's start time"),
            }
        });
        let survived = child.try_wait().unwrap().is_none();

        child.kill().unwrap();
        child.wait().unwrap();

        assert_eq!(stopped, Ok(Leftover::Terminated));
        assert!(survived, "a replacement group got SIGKILL");
    }

    #[test]
    fn a_stubborn_group_still_ours_is_killed_after_the_grace() {
        let (mut child, pid, marker) = stubborn_group();

        let stopped = stop_owned(pid as libc::pid_t, Duration::from_millis(300), || {
            leader(pid, &marker)
        });

        child.wait().unwrap();

        assert_eq!(stopped, Ok(Leftover::Killed));
    }
}
