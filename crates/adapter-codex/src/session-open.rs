use zenro_contract::adapter::{AdapterEvent, TurnRequest};
use zenro_contract::ids::NativeSessionId;

use super::{Advance, Session};
use crate::wire::initialize_line;

/* what a parked process's next turn needs */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveThread {
    pub id: String,
    /* sent on turn/start, like the first turn */
    pub model: Option<String>,
    pub reported_model: String,
}

impl Session {
    pub fn warm(request: TurnRequest, thread: LiveThread) -> Self {
        Self {
            model: thread.model.clone(),
            request,
            pages: 0,
            opened: Some(thread),
            turn_id: None,
            accepted: false,
        }
    }

    pub fn opened(&self) -> Option<&LiveThread> {
        self.opened.as_ref()
    }

    pub fn opening(&self) -> Advance {
        let Some(thread) = &self.opened else {
            return Advance::OpenThread(vec![initialize_line()]);
        };

        Advance::StartTurn {
            started: Box::new(AdapterEvent::SessionStarted {
                native_session_id: NativeSessionId(thread.id.clone()),
                model: thread.reported_model.clone(),
            }),
            line: self.first_line(&thread.id),
        }
    }
}
