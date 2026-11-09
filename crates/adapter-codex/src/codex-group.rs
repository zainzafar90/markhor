use std::io;

use tokio::process::Child;
use tokio::time::timeout;

use crate::timeouts::Timeouts;

pub struct ProcessGroup {
    id: libc::pid_t,
    armed: bool,
}

impl ProcessGroup {
    pub fn from_leader(pid: u32) -> io::Result<Self> {
        let id = libc::pid_t::try_from(pid)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "pid out of range"))?;

        Ok(Self { id, armed: true })
    }

    /* only after the leader is reaped */
    pub fn release(mut self) {
        self.armed = false;
    }

    pub fn terminate(&self) {
        self.signal(libc::SIGTERM);
    }

    pub fn kill(&self) {
        self.signal(libc::SIGKILL);
    }

    fn signal(&self, signal: libc::c_int) {
        /* SAFETY: signals only our own group */
        let sent = unsafe { libc::killpg(self.id, signal) };

        if sent == 0 {
            return;
        }

        let error = io::Error::last_os_error();

        if signal_warning(&error) {
            tracing::warn!(group = self.id, signal, %error, "signal to codex group failed");
        }
    }
}

/* EPERM: only zombies remain in our group */
fn signal_warning(error: &io::Error) -> bool {
    !matches!(error.raw_os_error(), Some(libc::ESRCH | libc::EPERM))
}

impl Drop for ProcessGroup {
    fn drop(&mut self) {
        if self.armed {
            self.kill();
        }
    }
}

pub async fn stop_process(child: &mut Child, group: ProcessGroup, timeouts: &Timeouts) {
    if timeout(timeouts.interrupt_grace, child.wait())
        .await
        .is_err()
    {
        group.terminate();

        if timeout(timeouts.kill_grace, child.wait()).await.is_err() {
            tracing::warn!("codex ignored SIGTERM; killing its group");
        }
    }

    group.kill();

    match child.wait().await {
        Ok(_) => group.release(),
        Err(error) => tracing::warn!(%error, "could not reap codex process"),
    }
}

#[cfg(test)]
mod tests {
    use super::signal_warning;
    use std::io;

    #[test]
    fn an_exited_leaders_permission_error_is_not_a_warning() {
        assert!(!signal_warning(&io::Error::from_raw_os_error(libc::EPERM)));
        assert!(!signal_warning(&io::Error::from_raw_os_error(libc::ESRCH)));
        assert!(signal_warning(&io::Error::from_raw_os_error(libc::EIO)));
    }
}
