use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::leader_exit::exited_unreaped;
use crate::process_table::{ProcessRow, read_process_table};
use crate::tool_groups::ToolGroups;

/* pi's group plus the tool groups it spawned */
pub struct ProcessGroup {
    id: libc::pid_t,
    armed: bool,
    reaped: AtomicBool,
    tools: Arc<Mutex<ToolGroups>>,
}

impl ProcessGroup {
    pub fn from_leader(pid: u32) -> io::Result<Self> {
        let id = libc::pid_t::try_from(pid)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "pid out of range"))?;

        Ok(Self {
            id,
            armed: true,
            reaped: AtomicBool::new(false),
            tools: Arc::new(Mutex::new(ToolGroups::default())),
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

    /* ignored once the leader is reaped */
    pub fn note_tools(&self, table: &[ProcessRow]) {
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

    /* never waits on a process listing */
    fn signal_all(&self, signal: libc::c_int) {
        if !self.reaped.load(Ordering::SeqCst) {
            signal_group(self.id, signal);
        }

        if self.tools.lock().is_ok_and(|tools| tools.is_empty()) {
            return;
        }

        let tools = Arc::clone(&self.tools);
        let group = self.id;

        match tokio::runtime::Handle::try_current() {
            Ok(runtime) => {
                runtime.spawn(signal_tools(tools, group, signal));
            }
            Err(_) => tracing::warn!(group, "no runtime; pi tool groups left alone"),
        }
    }
}

/* a fresh listing proves each group still ours */
async fn signal_tools(tools: Arc<Mutex<ToolGroups>>, group: libc::pid_t, signal: libc::c_int) {
    let table = match read_process_table().await {
        Ok(table) => table,
        Err(error) => {
            tracing::warn!(group, %error, "cannot list processes; pi tool groups left alone");

            return;
        }
    };

    let owned = match tools.lock() {
        Ok(mut tools) => tools.ours(&table),
        Err(_) => {
            tracing::error!(group, "pi tool group record poisoned");

            return;
        }
    };

    for tool in owned {
        signal_group(tool, signal);
    }
}

fn signal_group(group: libc::pid_t, signal: libc::c_int) {
    /* SAFETY: only groups proven ours */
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
