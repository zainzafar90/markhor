use std::path::Path;

use markhor_contract::adapter::{AdapterError, TurnEndStatus, TurnRequest};
use markhor_contract::agent_controls::PlanMode;
use markhor_contract::agent_stdout_lines::AgentLines;
use markhor_contract::stderr_drain::StderrDrain;
use markhor_contract::stderr_tail::StderrTail;
use markhor_contract::warm::Parking;
use tokio::process::{Child, ChildStdout};

use crate::adapter::Timeouts;
use crate::codex_parked::ParkedCodex;
use crate::drive::{Driver, Outcome, Stop};
use crate::group::ProcessGroup;
use crate::launch::{app_server_args, resolve_binary, spawn_app_server};
use crate::session::LiveThread;
use crate::spawn_extras::app_server_argv;
use crate::stdin::{StdinLink, spawn_writer};
use crate::turn::stop_process;

/* one reader per process: buffered bytes survive */
pub type StdoutLines = AgentLines<ChildStdout>;

/* group stays armed: dropping ends the process */
pub struct LiveCodex {
    pub child: Child,
    pub group: ProcessGroup,
    pub stdin: StdinLink,
    pub lines: StdoutLines,
    pub stderr: StderrTail,
    /* aborts the reader when the process is done */
    pub drain: Option<StderrDrain>,
}

pub enum Agent {
    Spawned(Child, ProcessGroup),
    Parked(ParkedCodex),
}

/* a dead or other-thread agent goes cold */
pub fn claim_agent(
    parking: &Parking<ParkedCodex>,
    binary: &Path,
    request: &TurnRequest,
) -> Result<(Agent, u32), AdapterError> {
    if let Some(mut parked) = parking.take(request.conversation_id) {
        /* a cut never reuses the parked thread */
        let same_thread = request.resume
            && request.cut.is_none()
            && parked.thread.id == request.native_session_id.0
            && (parked.thread.experimental || request.controls.plan == PlanMode::Off);

        if let (true, true, Some(leader)) = (same_thread, parked.alive(), parked.leader()) {
            return Ok((Agent::Parked(parked), leader));
        }
    }

    let binary = resolve_binary(binary, std::env::var_os("PATH"))?;
    let args = app_server_argv(app_server_args(request.subagents), &request.spawn);
    let (child, group, leader) = spawn_app_server(&binary, &request.cwd, &args, &request.spawn)?;

    Ok((Agent::Spawned(child, group), leader))
}

/* None: pipes missing, process already stopped */
pub async fn attach(
    mut child: Child,
    group: ProcessGroup,
    timeouts: &Timeouts,
) -> Option<LiveCodex> {
    let tail = StderrTail::default();

    let drain = child
        .stderr
        .take()
        .map(|stderr| StderrDrain::start(stderr, tail.clone(), "codex"));

    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        group.kill();
        stop_process(&mut child, group, timeouts).await;

        return None;
    };

    Some(LiveCodex {
        child,
        group,
        stdin: spawn_writer(stdin),
        lines: AgentLines::new(stdout),
        stderr: tail,
        drain,
    })
}

/* only a clean, fully answered turn parks */
pub fn parkable(outcome: &Outcome, driver: &Driver, child: &mut Child) -> Option<LiveThread> {
    let Outcome::Stopped(Stop::Turn(end)) = outcome else {
        return None;
    };

    let settled = end.status == TurnEndStatus::Completed
        && driver.session.accepted()
        && driver.pending.is_empty();

    if !settled || !matches!(child.try_wait(), Ok(None)) {
        return None;
    }

    driver.session.opened().cloned()
}
