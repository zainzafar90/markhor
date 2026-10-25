use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::leader_exit::exited_unreaped;

pub struct ProcessGroup {
    id: libc::pid_t,
    armed: bool,
    reaped: AtomicBool,
}

impl ProcessGroup {
    pub fn from_leader(pid: u32) -> io::Result<Self> {
        let id = libc::pid_t::try_from(pid)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "pid out of range"))?;

        Ok(Self {
            id,
            armed: true,
            reaped: AtomicBool::new(false),
        })
    }

    /* only after the leader is reaped */
    pub fn release(mut self) {
        self.armed = false;
    }

    /* its id may be reused; never signal it */
    pub fn leader_reaped(&self) {
        self.reaped.store(true, Ordering::SeqCst);
    }

    /* returns unreaped; unknown state counts as reaped */
    pub async fn leader_exit(&self) {
        if let Err(error) = exited_unreaped(self.id).await {
            tracing::warn!(group = self.id, %error, "cannot watch pi's exit; group left alone");
            self.leader_reaped();
        }
    }

    pub fn terminate(&self) {
        self.signal_all(libc::SIGTERM);
    }

    pub fn kill(&self) {
        self.signal_all(libc::SIGKILL);
    }

    fn signal_all(&self, signal: libc::c_int) {
        if !self.reaped.load(Ordering::SeqCst) {
            signal_group(self.id, signal);
        }
    }
}

fn signal_group(group: libc::pid_t, signal: libc::c_int) {
    /* SAFETY: only while the unreaped leader pins it */
    let sent = unsafe { libc::killpg(group, signal) };

    if sent == 0 {
        return;
    }

    let error = io::Error::last_os_error();

    if error.raw_os_error() != Some(libc::ESRCH) {
        tracing::warn!(group, signal, %error, "signal to pi group failed");
    }
}

impl Drop for ProcessGroup {
    fn drop(&mut self) {
        if self.armed {
            self.kill();
        }
    }
}

#[cfg(test)]
#[path = "group-tests.rs"]
mod tests;
