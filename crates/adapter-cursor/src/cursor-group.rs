use std::io::{self, PipeWriter};
use std::process::ExitStatus;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout};
use tokio::time::timeout;

use crate::leader_exit::{exited_unreaped, peek_exit};
use crate::scope::Scope;
use crate::scope_run::scoped_cleanup;
use crate::timeouts::Timeouts;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cleanup {
    Reaped,
    Unknown(String),
}

/* the agent leader and the group it pins */
pub struct ProcessGroup {
    child: Child,
    id: libc::pid_t,
    /* false once reaped or its exit unwatchable */
    owned: AtomicBool,
    exit: Option<ExitStatus>,
    /* closed on our death; launcher ends the group */
    pub(crate) owner: Option<PipeWriter>,
    scope: Option<Scope>,
}

impl ProcessGroup {
    pub fn new(mut child: Child, owner: PipeWriter) -> io::Result<Self> {
        let Some(id) = child.id().and_then(|pid| libc::pid_t::try_from(pid).ok()) else {
            if let Err(error) = child.start_kill() {
                tracing::warn!(%error, "could not kill unowned cursor-agent child");
            }

            return Err(io::Error::other("cursor-agent has no usable pid"));
        };

        Ok(Self {
            child,
            id,
            owned: AtomicBool::new(true),
            exit: None,
            owner: Some(owner),
            scope: None,
        })
    }

    pub fn with_scope(mut self, scope: Option<Scope>) -> Self {
        self.scope = scope;

        self
    }

    pub fn leader(&self) -> u32 {
        self.id.unsigned_abs()
    }

    pub fn pipes(&mut self) -> (Option<ChildStdin>, Option<ChildStdout>, Option<ChildStderr>) {
        (
            self.child.stdin.take(),
            self.child.stdout.take(),
            self.child.stderr.take(),
        )
    }

    /* known only after the reap */
    pub fn exit_status(&self) -> Option<ExitStatus> {
        self.exit
    }

    pub fn owned(&self) -> bool {
        self.owned.load(Ordering::SeqCst)
    }

    /* an error leaves ownership unknown for good */
    pub async fn leader_exit(&self) -> io::Result<()> {
        if !self.owned() {
            return Err(io::Error::other("the agent's group is no longer ours"));
        }

        let watched = exited_unreaped(self.id).await;

        if watched.is_err() {
            self.owned.store(false, Ordering::SeqCst);
        }

        watched
    }

    /* what Ctrl-C sends: the CLI cancels natively */
    pub fn interrupt(&self) {
        self.signal(libc::SIGINT);
    }

    pub fn terminate(&self) {
        self.signal(libc::SIGTERM);
    }

    pub fn kill(&self) {
        self.signal(libc::SIGKILL);
    }

    /* grace, then TERM, then KILL; reap last */
    pub async fn stop(&mut self, timeouts: &Timeouts) -> Cleanup {
        if timeout(timeouts.interrupt_grace, self.leader_exit())
            .await
            .is_err()
        {
            self.terminate();

            if timeout(timeouts.kill_grace, self.leader_exit())
                .await
                .is_err()
            {
                tracing::warn!(
                    group = self.id,
                    "cursor-agent ignored SIGTERM; killing its group"
                );
            }
        }

        /* the unreaped leader still pins the group id */
        self.kill();

        let scope = match &self.scope {
            Some(scope) => scope.stop().await,
            None => Ok(()),
        };

        scoped_cleanup(self.reap(timeouts.kill_grace).await, scope)
    }

    pub async fn reap(&mut self, bound: Duration) -> Cleanup {
        let cleanup = match timeout(bound, self.child.wait()).await {
            Ok(Ok(status)) => {
                self.owned.store(false, Ordering::SeqCst);
                self.exit = Some(status);

                return Cleanup::Reaped;
            }
            Ok(Err(error)) => {
                self.owned.store(false, Ordering::SeqCst);

                Cleanup::Unknown(format!("cannot reap cursor-agent: {error}"))
            }
            Err(_) => Cleanup::Unknown(format!("cursor-agent did not exit within {bound:?}")),
        };

        tracing::error!(
            group = self.id,
            ?cleanup,
            "cursor-agent may still be running"
        );

        cleanup
    }

    fn signal(&self, signal: libc::c_int) {
        if !self.owned() {
            return;
        }

        /* SAFETY: only while the unreaped leader pins it */
        let sent = unsafe { libc::killpg(self.id, signal) };

        if sent == 0 {
            return;
        }

        let error = io::Error::last_os_error();

        let exited =
            error.raw_os_error() == Some(libc::EPERM) && matches!(peek_exit(self.id), Ok(true));

        if signal_warning(&error, exited) {
            tracing::warn!(group = self.id, signal, %error, "signal to cursor-agent group failed");
        } else if exited {
            tracing::debug!(group = self.id, signal, %error, "cursor-agent group leader already ended");
        }
    }
}

fn signal_warning(error: &io::Error, exited: bool) -> bool {
    error.raw_os_error() != Some(libc::ESRCH)
        && !(exited && error.raw_os_error() == Some(libc::EPERM))
}

/* runs before the child field can be reaped */
impl Drop for ProcessGroup {
    fn drop(&mut self) {
        self.kill();
        drop(self.owner.take());
    }
}
