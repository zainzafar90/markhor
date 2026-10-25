use std::io;
use std::time::Duration;

/* ponytail: polled; a SIGCHLD stream if latency matters */
const EXIT_POLL: Duration = Duration::from_millis(20);

/* unreaped, the zombie still pins its pgid */
pub async fn exited_unreaped(pid: libc::pid_t) -> io::Result<()> {
    loop {
        if peek_exit(pid)? {
            return Ok(());
        }

        tokio::time::sleep(EXIT_POLL).await;
    }
}

/* never blocks, never reaps */
pub fn peek_exit(pid: libc::pid_t) -> io::Result<bool> {
    let id = libc::id_t::try_from(pid)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "pid out of range"))?;

    /* SAFETY: zeroed siginfo is valid; WNOWAIT never reaps */
    let mut info: libc::siginfo_t = unsafe { std::mem::zeroed() };
    let options = libc::WEXITED | libc::WNOHANG | libc::WNOWAIT;
    let result = unsafe { libc::waitid(libc::P_PID, id, &mut info, options) };

    if result == 0 {
        return Ok(info.si_signo == libc::SIGCHLD);
    }

    let error = io::Error::last_os_error();

    match error.kind() {
        io::ErrorKind::Interrupted => Ok(false),
        _ => Err(error),
    }
}
