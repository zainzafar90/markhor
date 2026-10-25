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
    /* a new model rides this turn/start */
    pub fn warm(request: TurnRequest, thread: LiveThread) -> Self {
        let model = request.model.clone().or(thread.model);
        let reported_model = match &request.model {
            Some(asked) if *asked != thread.reported_model => asked.clone(),
            _ => thread.reported_model,
        };

        Self {
            model: model.clone(),
            request,
            pages: 0,
            opened: Some(LiveThread {
                id: thread.id,
                model,
                reported_model,
            }),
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

        let line = match self.first_line(&thread.id) {
            Ok(line) => line,
            Err(error) => return super::reject(error),
        };

        Advance::StartTurn {
            started: Box::new(AdapterEvent::SessionStarted {
                native_session_id: NativeSessionId(thread.id.clone()),
                model: thread.reported_model.clone(),
            }),
            line,
        }
    }
}
