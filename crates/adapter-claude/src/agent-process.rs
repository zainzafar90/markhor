use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::{Child, ChildStderr, ChildStdout};
use tokio::time::timeout;
use zenro_contract::adapter::TurnEndStatus;

use crate::adapter::Timeouts;
use crate::ending::TurnEnd;
use crate::group::ProcessGroup;
use crate::reference::ReferenceGuard;
use crate::stdin::{StdinLink, spawn_writer};

/* dropping it kills the group */
pub struct ClaudeProcess {
    pub child: Child,
    pub group: ProcessGroup,
    pub stdin: StdinLink,
    /* never rebuild: holds buffered frames */
    pub stdout: Lines<BufReader<ChildStdout>>,
    pub guard: ReferenceGuard,
}

impl ClaudeProcess {
    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

pub enum Agent {
    Cold {
        child: Child,
        group: ProcessGroup,
        guard: ReferenceGuard,
    },
    Warm(ClaudeProcess),
}

impl Agent {
    pub fn leader(&self) -> Option<u32> {
        match self {
            Self::Cold { child, .. } => child.id(),
            Self::Warm(process) => process.child.id(),
        }
    }

    pub async fn open(self, timeouts: &Timeouts) -> Result<ClaudeProcess, TurnEnd> {
        let (mut child, group, guard) = match self {
            Self::Warm(process) => return Ok(process),
            Self::Cold {
                child,
                group,
                guard,
            } => (child, group, guard),
        };

        if let Some(stderr) = child.stderr.take() {
            tokio::spawn(log_stderr(stderr));
        }

        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            group.kill();
            stop_process(&mut child, group, timeouts).await;

            return Err(TurnEnd::new(
                TurnEndStatus::Failed,
                Some("agent pipes unavailable".into()),
            ));
        };

        Ok(ClaudeProcess {
            child,
            group,
            stdin: spawn_writer(stdin),
            stdout: BufReader::new(stdout).lines(),
            guard,
        })
    }
}

pub async fn stop_process(child: &mut Child, group: ProcessGroup, timeouts: &Timeouts) {
    if timeout(timeouts.interrupt_grace, child.wait())
        .await
        .is_err()
    {
        group.terminate();

        if timeout(timeouts.kill_grace, child.wait()).await.is_err() {
            tracing::warn!("claude ignored SIGTERM; killing its group");
        }
    }

    group.kill();

    match child.wait().await {
        Ok(_) => group.release(),
        Err(error) => tracing::warn!(%error, "could not reap claude process"),
    }
}

async fn log_stderr(stderr: ChildStderr) {
    let mut lines = BufReader::new(stderr).lines();

    loop {
        match lines.next_line().await {
            Ok(Some(line)) => tracing::debug!(%line, "claude stderr"),
            Ok(None) => return,
            Err(error) => {
                tracing::debug!(%error, "claude stderr read failed");

                return;
            }
        }
    }
}
