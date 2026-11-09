use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::ids::ConversationId;
use markhor_contract::stderr_drain::StderrDrain;
use markhor_contract::stderr_tail::StderrTail;
use markhor_contract::warm::{Parking, WarmActivity, WarmRelease, released};
use tokio::sync::mpsc;

use crate::acp_init::AgentCaps;
use crate::acp_io::Conn;
use crate::acp_process::{Cleanup, ProcessGroup};
use crate::acp_session::Opened;
use crate::acp_timeouts::Timeouts;

/* fields drop in order: conn, kill, stderr */
pub struct Live {
    pub conn: Conn,
    pub group: ProcessGroup,
    pub drain: StderrDrain,
    pub tail: StderrTail,
}

/* the handshake and session a warm turn skips */
pub struct Session {
    pub opened: Opened,
    pub caps: AgentCaps,
}

#[derive(PartialEq, Eq)]
pub struct Place {
    pub cwd: String,
    pub origin: Option<String>,
}

impl Place {
    pub fn of(request: &TurnRequest) -> Self {
        Self {
            cwd: request.cwd.clone(),
            origin: request.spawn.origin.clone(),
        }
    }
}

/* dropping it kills the agent */
pub struct ParkedAcp {
    live: Live,
    session: Session,
    place: Place,
}

impl ParkedAcp {
    pub fn new(live: Live, session: Session, place: Place) -> Self {
        Self {
            live,
            session,
            place,
        }
    }

    pub fn leader(&self) -> u32 {
        self.live.group.leader()
    }

    pub fn alive(&self) -> bool {
        self.live.group.alive()
    }

    pub fn into_parts(self) -> (Live, Session) {
        (self.live, self.session)
    }

    /* same session, same place, nothing unread from the agent */
    pub fn reusable(&mut self, request: &TurnRequest) -> bool {
        let same = request.resume
            && request.cut.is_none()
            && request.native_session_id.0 == self.session.opened.session_id
            && Place::of(request) == self.place;

        /* unread frames could be a request the agent awaits */
        self.live.conn.drain_notes();

        same && self.alive() && !self.live.conn.watch.has_ahead()
    }

    /* stdin eof lets the agent save */
    pub fn release(self, timeouts: Timeouts) -> WarmRelease {
        let Live {
            conn, mut group, ..
        } = self.live;

        drop(conn);

        Box::pin(async move {
            match group.stop(timeouts.exit_grace, timeouts.kill_grace).await {
                Cleanup::Reaped => Ok(()),
                Cleanup::Unknown(reason) => Err(reason),
            }
        })
    }
}

/* parked before Ended: the next turn may follow */
pub async fn park(
    parking: &Parking<ParkedAcp>,
    conversation_id: ConversationId,
    parked: ParkedAcp,
    events: &mpsc::Sender<AdapterEvent>,
) {
    let ended = AdapterEvent::Ended {
        status: TurnEndStatus::Completed,
        error: None,
    };

    parking
        .park_and_report(conversation_id, parked, events, ended)
        .await;
}

pub fn release_parked(
    parking: &Parking<ParkedAcp>,
    conversation_id: ConversationId,
    timeouts: Timeouts,
) -> WarmRelease {
    match parking.take(conversation_id) {
        Some(parked) => parked.release(timeouts),
        None => released(),
    }
}

pub fn parked_activity(
    parking: &Parking<ParkedAcp>,
    conversation_id: ConversationId,
) -> Option<WarmActivity> {
    parking.inspect(conversation_id, |_| WarmActivity {
        busy: false,
        last_output: None,
    })
}
