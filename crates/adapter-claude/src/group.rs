use std::io;

use crate::refresh_lock::RefreshLock;

pub struct ProcessGroup {
    id: libc::pid_t,
    armed: bool,
    refresh: RefreshLock,
}

impl ProcessGroup {
    pub fn from_leader(pid: u32) -> io::Result<Self> {
        let id = libc::pid_t::try_from(pid)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "pid out of range"))?;

        Ok(Self {
            id,
            armed: true,
            refresh: RefreshLock::default(),
        })
    }

    pub fn with_refresh(mut self, refresh: RefreshLock) -> Self {
        self.refresh = refresh;

        self
    }

    /* before EOF or a signal */
    pub async fn settle_refresh(&self) {
        self.refresh.settle().await;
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

        if error.raw_os_error() != Some(libc::ESRCH) {
            tracing::warn!(group = self.id, signal, %error, "signal to claude group failed");
        }
    }
}

impl Drop for ProcessGroup {
    fn drop(&mut self) {
        if self.armed {
            self.kill();
        }
    }
}
