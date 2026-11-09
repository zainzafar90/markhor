use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::stderr_drain::StderrDrain;
use markhor_contract::stderr_tail::StderrTail;
use markhor_contract::warm::Parking;
use tokio::sync::mpsc;

use crate::acp_caps::Learned;
use crate::acp_end::TurnEnd;
use crate::acp_io::Conn;
use crate::acp_launch::Pipes;
use crate::acp_parked::{Live, ParkedAcp, Place, Session, park};
use crate::acp_process::{Cleanup, ProcessGroup};
use crate::acp_prompt::Channels;
use crate::acp_spec::AcpAgentSpec;
use crate::acp_timeouts::Timeouts;
use crate::acp_turn_drive::{Driven, drive};
use crate::acp_turn_explain::explain;

/* detached children may hold stderr open */
const DRAIN_BOUND: Duration = Duration::from_millis(200);
const EXIT_SETTLE: Duration = Duration::from_millis(250);

pub struct Fresh {
    pub group: ProcessGroup,
    pub pipes: Pipes,
}

pub enum Agent {
    Cold(Box<Fresh>),
    Warm(Box<ParkedAcp>),
}

impl Agent {
    pub fn leader(&self) -> u32 {
        match self {
            Self::Cold(fresh) => fresh.group.leader(),
            Self::Warm(parked) => parked.leader(),
        }
    }
}

pub struct TurnSetup {
    pub spec: AcpAgentSpec,
    pub request: TurnRequest,
    pub agent: Agent,
    pub parking: Arc<Parking<ParkedAcp>>,
    pub events: mpsc::Sender<AdapterEvent>,
    pub channels: Channels,
    pub timeouts: Timeouts,
    pub learned: Arc<Learned>,
}

fn open_agent(agent: Agent) -> (Live, Option<Session>) {
    match agent {
        Agent::Warm(parked) => {
            let (live, session) = parked.into_parts();

            (live, Some(session))
        }
        Agent::Cold(fresh) => {
            let Fresh { group, pipes } = *fresh;
            let tail = StderrTail::default();
            let drain = start_stderr(pipes.stderr, tail.clone());
            let conn = Conn::attach(pipes.stdin, pipes.stdout);

            (
                Live {
                    conn,
                    group,
                    drain,
                    tail,
                },
                None,
            )
        }
    }
}

pub async fn run_turn(setup: TurnSetup) {
    let TurnSetup {
        spec,
        request,
        agent,
        parking,
        events,
        mut channels,
        timeouts,
        learned,
    } = setup;
    let (mut live, warm) = open_agent(agent);
    let driven = drive(
        &mut live.conn,
        (&spec, &request, &learned),
        (&events, &mut channels),
        (timeouts, warm),
    )
    .await;
    let Driven { end, session } = driven;
    let parkable = session.filter(|_| request.keep_warm && live.group.alive());

    if let (Some(session), Some(_)) = (parkable, end.as_ref()) {
        let parked = ParkedAcp::new(live, session, Place::of(&request));

        return park(&parking, request.conversation_id, parked, &events).await;
    }

    finish(live, end, &events, timeouts).await;
}

async fn finish(
    live: Live,
    end: Option<TurnEnd>,
    events: &mpsc::Sender<AdapterEvent>,
    timeouts: Timeouts,
) {
    let Live {
        conn,
        mut group,
        mut drain,
        tail,
    } = live;
    let graceful = end
        .as_ref()
        .is_some_and(|end| end.status == TurnEndStatus::Completed);

    let broken = end
        .as_ref()
        .is_some_and(|end| matches!(end.status, TurnEndStatus::Failed | TurnEndStatus::Unknown));

    if broken {
        group.settle_exit(EXIT_SETTLE).await;
    }

    let died = !group.alive();

    /* stdin eof lets the agent save */
    drop(conn);

    let grace = if graceful {
        timeouts.exit_grace
    } else {
        Duration::ZERO
    };
    let cleanup = group.stop(grace, timeouts.kill_grace).await;

    drain.settle(DRAIN_BOUND).await;

    let Some(end) = end else {
        if let Cleanup::Unknown(reason) = cleanup {
            tracing::warn!(%reason, "agent cleanup failed after a completed turn");
        }

        return;
    };

    send_end(events, explain(end, (&tail, &group, died), cleanup)).await;
}

async fn send_end(events: &mpsc::Sender<AdapterEvent>, end: TurnEnd) {
    for event in end.into_events() {
        if events.send(event).await.is_err() {
            tracing::debug!("turn ended after its receiver closed");

            return;
        }
    }
}

fn start_stderr<R>(stderr: R, tail: StderrTail) -> StderrDrain
where
    R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
    StderrDrain::start(stderr, tail, "acp")
}

#[cfg(test)]
#[path = "acp-stderr-tests.rs"]
mod stderr_tests;
