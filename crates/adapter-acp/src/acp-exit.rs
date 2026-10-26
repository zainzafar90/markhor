use std::io;
use std::time::Duration;

/* polled; a SIGCHLD stream if latency ever matters */
const EXIT_POLL: Duration = Duration::from_millis(20);

/* unreaped, so the zombie still pins the group id */
pub async fn leader_exited(pid: libc::pid_t) {
    loop {
        match peek_exit(pid) {
            Ok(false) => tokio::time::sleep(EXIT_POLL).await,
            Ok(true) => return,
            Err(error) => {
                tracing::debug!(%error, "agent exit not watchable");

                return;
            }
        }
    }
}

/* never blocks, never reaps */
fn peek_exit(pid: libc::pid_t) -> io::Result<bool> {
    let id = libc::id_t::try_from(pid)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "pid out of range"))?;

    /* SAFETY: zeroed siginfo is valid; WNOWAIT never reaps */
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let options = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
    let result = unsafe { libc::waitid(libc::P_PID, id, &mut info, options) };

    match result {
        0 => Ok(info.si_signo == libc::SIGCHLD),
        _ => Err(io::Error::last_os_error()),
    }
}
