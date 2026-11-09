use std::io;
use std::sync::atomic::Ordering;

use crate::group_exit::leader_exited;
use crate::mcp_config::McpConfigFile;
use crate::refresh_lock::RefreshLock;
use markhor_run_cgroup::RunCgroup;

pub struct ProcessGroup {
    id: libc::pid_t,
    armed: bool,
    refresh: RefreshLock,
    lease: Option<RunCgroup>,
    /* held: token file lives as long as process */
    _config: Option<Box<McpConfigFile>>,
}

impl ProcessGroup {
    pub fn from_leader(pid: u32) -> io::Result<Self> {
        let id = libc::pid_t::try_from(pid)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "pid out of range"))?;

        Ok(Self {
            id,
            armed: true,
            refresh: RefreshLock::default(),
            lease: None,
            _config: None,
        })
    }

    pub fn with_refresh(mut self, refresh: RefreshLock) -> Self {
        self.refresh = refresh;

        self
    }

    pub fn with_files(mut self, config: Option<McpConfigFile>) -> Self {
        self._config = config.map(Box::new);

        self
    }

    pub fn with_lease(mut self, lease: Option<RunCgroup>) -> Self {
        self.lease = lease;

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
        signal_group(self.id, signal);
    }
}

pub(crate) fn signal_group(id: libc::pid_t, signal: libc::c_int) {
    /* SAFETY: signals only our own group */
    let sent = unsafe { libc::killpg(id, signal) };

    if sent == 0 {
        return;
    }

    let error = io::Error::last_os_error();

    let exited = error.raw_os_error() == Some(libc::EPERM) && leader_exited(id);

    if signal_warning(&error, exited) {
        tracing::warn!(group = id, signal, %error, "signal to claude group failed");
    } else if exited {
        tracing::debug!(group = id, signal, %error, "claude group leader already ended");
    }
}

fn signal_warning(error: &io::Error, exited: bool) -> bool {
    error.raw_os_error() != Some(libc::ESRCH)
        && !(exited && error.raw_os_error() == Some(libc::EPERM))
}

impl Drop for ProcessGroup {
    fn drop(&mut self) {
        if self.armed && !self.refresh.retained.load(Ordering::SeqCst) {
            let id = self.id;

            if !self
                .refresh
                .defer_while_held(move || signal_group(id, libc::SIGKILL))
            {
                self.kill();
            }
        }

        /* fails while members remain; boot sweeps it */
        if let Some(lease) = &self.lease
            && let Err(error) = lease.remove()
        {
            tracing::debug!(group = self.id, %error, "run cgroup kept");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ProcessGroup, signal_warning};
    use markhor_run_cgroup::RunCgroup;
    use std::io;

    #[test]
    fn a_released_group_removes_its_empty_lease() {
        let base = tempfile::tempdir().unwrap();

        std::fs::write(base.path().join("cgroup.procs"), "").unwrap();

        let lease = RunCgroup::create_in(base.path(), "r1").unwrap();
        let dir = base.path().join(format!(
            "markhor-run-{}-r1",
            markhor_run_cgroup::namespace()
        ));

        ProcessGroup::from_leader(std::process::id())
            .unwrap()
            .with_lease(Some(lease))
            .release();

        assert!(!dir.exists());
    }

    #[test]
    fn zombie_permission_noise_is_debug_but_live_signal_failures_still_warn() {
        let permission = io::Error::from_raw_os_error(libc::EPERM);

        assert!(signal_warning(&permission, false));
        assert!(!signal_warning(&permission, true));
        assert!(signal_warning(
            &io::Error::from_raw_os_error(libc::EIO),
            true
        ));
        assert!(!signal_warning(
            &io::Error::from_raw_os_error(libc::ESRCH),
            false
        ));
    }
}
