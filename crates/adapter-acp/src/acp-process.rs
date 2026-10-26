use std::io;
use std::process::ExitStatus;
use std::time::Duration;

use crate::acp_exit::leader_exited;
use tokio::process::Child;
use tokio::time::timeout;

/* the agent's leader and the group it pins */
pub struct ProcessGroup {
    child: Child,
    id: libc::pid_t,
    /* false once reaped: the group id may be reused */
    owned: bool,
    exit: Option<ExitStatus>,
}

impl ProcessGroup {
    pub fn new(child: Child, id: libc::pid_t) -> Self {
        Self {
            child,
            id,
            owned: true,
            exit: None,
        }
    }

    pub fn leader(&self) -> u32 {
        self.id.unsigned_abs()
    }

    /* false on any doubt */
    pub fn alive(&mut self) -> bool {
        if !self.owned {
            return false;
        }

        match self.child.try_wait() {
            Ok(None) => true,
            Ok(Some(status)) => {
                /* try_wait reaped it, so the group id is free */
                self.owned = false;
                self.exit = Some(status);

                false
            }
            Err(error) => {
                tracing::warn!(%error, "cannot tell whether the agent is alive");

                false
            }
        }
    }

    pub fn exit_status(&self) -> Option<ExitStatus> {
        self.exit
    }

    pub fn kill(&self) {
        if !self.owned {
            return;
        }

        /* SAFETY: only while the unreaped leader pins the group */
        let sent = unsafe { libc::killpg(self.id, libc::SIGKILL) };

        if sent != 0 {
            let error = io::Error::last_os_error();

            if error.raw_os_error() != Some(libc::ESRCH) {
                tracing::warn!(group = self.id, %error, "signal to agent group failed");
            }
        }
    }

    /* lets a finished agent exit alone, then kills what is left and reaps */
    pub async fn stop(&mut self, grace: Duration, reap_bound: Duration) -> Cleanup {
        if self.owned && !grace.is_zero() {
            let exited = timeout(grace, leader_exited(self.id)).await;

            if exited.is_err() {
                tracing::debug!(
                    group = self.id,
                    "agent still running after its turn; killing"
                );
            }
        }

        self.kill();

        match timeout(reap_bound, self.child.wait()).await {
            Ok(Ok(status)) => {
                self.owned = false;
                self.exit = Some(status);

                Cleanup::Reaped
            }
            Ok(Err(error)) => {
                self.owned = false;

                Cleanup::Unknown(format!("cannot reap the agent: {error}"))
            }
            Err(_) => Cleanup::Unknown(format!("the agent did not exit within {reap_bound:?}")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cleanup {
    Reaped,
    Unknown(String),
}

/* runs before the child field can be reaped */
impl Drop for ProcessGroup {
    fn drop(&mut self) {
        self.kill();
    }
}
