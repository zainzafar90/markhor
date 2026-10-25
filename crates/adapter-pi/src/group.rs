use std::io;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::process_table::{ProcessRow, read_process_table};
use crate::tool_groups::ToolGroups;

/* pi's group plus the tool groups it spawned */
pub struct ProcessGroup {
    id: libc::pid_t,
    armed: bool,
    reaped: AtomicBool,
    tools: Mutex<ToolGroups>,
}

impl ProcessGroup {
    pub fn from_leader(pid: u32) -> io::Result<Self> {
        let id = libc::pid_t::try_from(pid)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "pid out of range"))?;

        Ok(Self {
            id,
            armed: true,
            reaped: AtomicBool::new(false),
            tools: Mutex::new(ToolGroups::default()),
        })
    }

    /* only after the leader is reaped */
    pub fn release(mut self) {
        self.armed = false;
    }

    /* its pid may be reused from now on */
    pub fn leader_reaped(&self) {
        self.reaped.store(true, Ordering::SeqCst);
    }

    pub async fn scan_tools(&self) {
        match tokio::task::spawn_blocking(read_process_table).await {
            Ok(Ok(table)) => self.note_tools(&table),
            Ok(Err(error)) => tracing::warn!(group = self.id, %error, "cannot list processes"),
            Err(error) => tracing::warn!(group = self.id, %error, "process scan task failed"),
        }
    }

    fn note_tools(&self, table: &[ProcessRow]) {
        if self.reaped.load(Ordering::SeqCst) {
            return;
        }

        match self.tools.lock() {
            Ok(mut tools) => tools.note(table, self.id),
            Err(_) => tracing::error!(group = self.id, "pi tool group record poisoned"),
        }
    }

    pub fn terminate(&self) {
        self.signal_all(libc::SIGTERM);
    }

    pub fn kill(&self) {
        self.signal_all(libc::SIGKILL);
    }

    /* tools first: pi may still be their parent */
    fn signal_all(&self, signal: libc::c_int) {
        match read_process_table() {
            Ok(table) => {
                self.note_tools(&table);

                for group in self.verified_tools(&table) {
                    signal_group(group, signal);
                }
            }
            Err(error) => {
                tracing::warn!(group = self.id, %error, "cannot list processes; pi tool groups left alone");
            }
        }

        signal_group(self.id, signal);
    }

    fn verified_tools(&self, table: &[ProcessRow]) -> Vec<libc::pid_t> {
        match self.tools.lock() {
            Ok(tools) => tools.ours(table),
            Err(_) => Vec::new(),
        }
    }
}

fn signal_group(group: libc::pid_t, signal: libc::c_int) {
    /* SAFETY: only groups this turn owns */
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
