use std::process::ExitStatus;
use std::time::Duration;

use markhor_contract::stderr_tail::{StderrTail, drain_stderr, exit_text};
use tokio::process::ChildStderr;
use tokio::task::JoinHandle;

use crate::ending::TurnEnd;

/* detached tools may hold stderr open */
const DRAIN_BOUND: Duration = Duration::from_millis(200);

/* pi's stderr tail; the task dies with it */
pub struct StderrDrain {
    tail: StderrTail,
    task: Option<JoinHandle<()>>,
}

impl StderrDrain {
    pub fn start(stderr: Option<ChildStderr>) -> Self {
        let tail = StderrTail::default();
        let task = stderr.map(|stderr| tokio::spawn(drain_stderr(stderr, tail.clone(), "pi")));

        Self { tail, task }
    }

    /* after the reap: what pi said, then why */
    pub async fn explain(&mut self, end: TurnEnd, exit: Option<ExitStatus>) -> TurnEnd {
        if let Some(task) = self.task.as_mut()
            && tokio::time::timeout(DRAIN_BOUND, task).await.is_err()
        {
            tracing::debug!("pi stderr still open after its exit");
        }

        let Some(error) = end.error.as_deref() else {
            return end;
        };
        let error = self
            .tail
            .explain(&format!("{error}; pi {}", exit_text(exit)));

        TurnEnd {
            error: Some(error),
            ..end
        }
    }
}

impl Drop for StderrDrain {
    fn drop(&mut self) {
        if let Some(task) = &self.task {
            task.abort();
        }
    }
}
