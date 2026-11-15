use std::time::Duration;

use markhor_contract::adapter::{TurnEndStatus, TurnRequest};
use markhor_contract::agent_mcp::McpAttach;
use markhor_contract::agent_stdout_lines::AgentLines;
use markhor_contract::background_task::BackgroundTask;
use markhor_contract::stderr_drain::StderrDrain;
use markhor_contract::stderr_tail::StderrTail;
use tokio::process::{Child, ChildStdout};
use tokio::time::timeout;

use crate::adapter::Timeouts;
use crate::ending::TurnEnd;
use crate::group::ProcessGroup;
use crate::held_child::HeldChild;
use crate::parked_agent::ParkedClaude;
use crate::reference::ReferenceGuard;
use crate::stdin::{StdinLink, spawn_writer};
use crate::subagent_tasks::SubagentTasks;
use crate::wire_control::interrupt_request_line;

/* what one process remembers across its turns */
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Carry {
    /* from the first init; re-reported on reuse */
    pub model: Option<String>,
    pub reports_lifecycle: bool,
    /* a turn nobody asked for is running */
    pub wake_open: bool,
    pub burst: crate::parked_burst::Burst,
    pub roster: Vec<BackgroundTask>,
    /* ScheduleWakeup calls awaiting their result */
    pub wakeup_calls: Vec<String>,
    /* epoch ms the agent's own wake-up is due */
    pub wakeup_due: Option<u64>,
    /* what the server was last told */
    pub wakeup_told: Option<u64>,
    /* a wake turn switched plan mode */
    pub plan_drifted: bool,
    /* control requests read while parked */
    pub held: Vec<String>,
    pub applied: Applied,
    /* the credential this process launched with */
    pub mcp: Option<McpAttach>,
    /* held approvals name their sub-agent next turn */
    pub subagents: SubagentTasks,
}

/* the model and effort the process runs with */
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Applied {
    pub model: Option<String>,
    pub effort: Option<String>,
}

impl Applied {
    pub fn of(request: &TurnRequest) -> Self {
        Self {
            model: request.model.clone(),
            effort: request.controls.effort.clone(),
        }
    }
}

impl Carry {
    pub fn busy(&self) -> bool {
        self.wake_open || !self.roster.is_empty() || !self.held.is_empty()
    }
}

/* dropping it kills the group */
pub struct ClaudeProcess {
    /* group first: kill precedes child drop */
    pub group: ProcessGroup,
    pub child: HeldChild,
    pub stdin: StdinLink,
    /* never rebuild: holds buffered frames */
    pub stdout: AgentLines<ChildStdout>,
    pub guard: ReferenceGuard,
    pub carry: Carry,
    pub stderr: StderrTail,
    pub stderr_drain: Option<StderrDrain>,
}

impl ClaudeProcess {
    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

/* the tail after EOF or the grace */
pub async fn settled_stderr(
    tail: &StderrTail,
    drain: Option<StderrDrain>,
    grace: Duration,
) -> StderrTail {
    if let Some(mut drain) = drain {
        drain.settle(grace).await;
    }

    tail.clone()
}

pub enum Agent {
    Cold {
        /* child drops first, claiming the group kill */
        child: Box<HeldChild>,
        group: ProcessGroup,
        guard: Box<ReferenceGuard>,
    },
    Warm(ParkedClaude),
}

impl Agent {
    pub fn leader(&self) -> Option<u32> {
        match self {
            Self::Cold { child, .. } => child.id(),
            Self::Warm(parked) => parked.leader(),
        }
    }

    pub async fn open(self, timeouts: &Timeouts) -> Result<ClaudeProcess, TurnEnd> {
        let (mut child, group, guard) = match self {
            Self::Warm(parked) => {
                return parked.resume().await.ok_or_else(|| {
                    TurnEnd::new(
                        TurnEndStatus::Failed,
                        Some("the warm agent was lost".into()),
                    )
                });
            }
            Self::Cold {
                child,
                group,
                guard,
            } => (child, group, *guard),
        };

        let tail = StderrTail::default();
        let stderr_drain = child
            .stderr
            .take()
            .map(|stderr| StderrDrain::start(stderr, tail.clone(), "claude"));

        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            group.kill();
            stop_process(&mut child, group, timeouts).await;

            return Err(TurnEnd::new(
                TurnEndStatus::Failed,
                Some("agent pipes unavailable".into()),
            ));
        };

        Ok(ClaudeProcess {
            child: *child,
            group,
            stdin: spawn_writer(stdin),
            stdout: AgentLines::new(stdout),
            guard,
            carry: Carry::default(),
            stderr: tail,
            stderr_drain,
        })
    }
}

pub async fn stop_process(child: &mut Child, group: ProcessGroup, timeouts: &Timeouts) {
    if timeout(timeouts.interrupt_grace, child.wait())
        .await
        .is_err()
    {
        group.settle_refresh().await;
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

/* cancel running work, then EOF, TERM, KILL */
pub async fn end_parked(process: ClaudeProcess, timeouts: &Timeouts) {
    let ClaudeProcess {
        mut child,
        group,
        mut stdin,
        carry,
        ..
    } = process;

    if carry.busy() {
        stdin.send(interrupt_request_line("markhor-release"));
    }

    group.settle_refresh().await;
    stdin.close();
    stop_process(&mut child, group, timeouts).await;
}
