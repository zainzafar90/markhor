use std::io;

pub fn leader_exited(pid: libc::pid_t) -> bool {
    let Ok(id) = libc::id_t::try_from(pid) else {
        return false;
    };

    /* observe exits without reaping the leader */
    /* SAFETY: zeroed siginfo is valid; WNOWAIT never reaps */
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let status = unsafe {
        libc::waitid(
            libc::P_PID,
            id,
            &mut info,
            libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
        )
    };

    if status == 0 {
        return info.si_signo == libc::SIGCHLD;
    }

    if io::Error::last_os_error().raw_os_error() != Some(libc::ECHILD) {
        return false;
    }

    /* SAFETY: signal 0 only checks existence */
    let exists = unsafe { libc::kill(pid, 0) };

    exists == -1 && io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

#[cfg(test)]
mod tests {
    use std::process::Command;
    use std::time::{Duration, Instant};

    use super::leader_exited;

    #[test]
    fn exit_checks_preserve_the_childs_status_until_its_owner_reaps_it() {
        let mut child = Command::new("sh").args(["-c", "exit 7"]).spawn().unwrap();
        let pid = libc::pid_t::try_from(child.id()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);

        while !leader_exited(pid) {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        }

        assert_eq!(child.wait().unwrap().code(), Some(7));
        assert!(leader_exited(pid));
    }

    #[test]
    fn a_live_leader_never_hides_a_permission_failure() {
        let mut child = Command::new("sleep").arg("30").spawn().unwrap();
        let pid = libc::pid_t::try_from(child.id()).unwrap();
        let exited = leader_exited(pid);

        child.kill().unwrap();
        child.wait().unwrap();

        assert!(!exited);
    }
}
