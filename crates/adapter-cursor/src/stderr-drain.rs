use std::process::ExitStatus;
use std::time::Duration;

use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::stderr_tail::{StderrTail, drain_stderr, exit_text};
use tokio::process::ChildStderr;
use tokio::task::JoinHandle;

use crate::ending::TurnEnd;
use crate::failure_class::classify;

/* detached tools may hold stderr open */
const DRAIN_BOUND: Duration = Duration::from_millis(200);

/* the CLI's stderr tail; the task dies with it */
pub struct StderrDrain {
    tail: StderrTail,
    task: Option<JoinHandle<()>>,
}

impl StderrDrain {
    pub fn start(stderr: Option<ChildStderr>) -> Self {
        let tail = StderrTail::default();
        let task =
            stderr.map(|stderr| tokio::spawn(drain_stderr(stderr, tail.clone(), "cursor-agent")));

        Self { tail, task }
    }

    /* after the reap: what it said, then why */
    pub async fn explain(
        &mut self,
        end: TurnEnd,
        exit: Option<ExitStatus>,
        saw_output: bool,
    ) -> TurnEnd {
        if let Some(task) = self.task.as_mut()
            && tokio::time::timeout(DRAIN_BOUND, task).await.is_err()
        {
            tracing::debug!("cursor-agent stderr still open after its exit");
        }

        let Some(error) = end.error.as_deref() else {
            return end;
        };
        /* a refusal is proven only if nothing was delivered */
        let refused = end.status == TurnEndStatus::Unknown && end.reason.is_none() && !saw_output;
        let reason = refused
            .then(|| self.tail.text().as_deref().and_then(classify))
            .flatten();
        let error = self
            .tail
            .explain(&format!("{error}; cursor-agent {}", exit_text(exit)));

        match reason {
            Some(reason) => TurnEnd {
                status: TurnEndStatus::Failed,
                error: Some(error),
                reason: Some(reason),
            },
            None => TurnEnd {
                error: Some(error),
                ..end
            },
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
