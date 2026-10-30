use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::ids::NativeSessionId;

use super::{Normalized, Normalizer, Stop};
use crate::ending::TurnEnd;
use crate::wire::SystemFrame;

impl Normalizer {
    /* a reused process: its init came turns ago */
    pub fn resume(&mut self, model: &str) {
        self.saw_init = true;
        self.model = Some(model.to_owned());
        self.context.started(model);
    }

    pub fn model(&self) -> Option<&str> {
        self.model.as_deref()
    }

    pub(super) fn system(&mut self, system: SystemFrame) -> Normalized {
        if system.subtype == "compact_boundary" {
            return Normalized::events(self.context.compacted(&system));
        }

        if system.subtype != "init" || self.saw_init {
            return Normalized::default();
        }

        self.saw_init = true;
        self.model = Some(system.model.clone());
        self.context.started(&system.model);

        if system.session_id != self.expected_session {
            let error = format!(
                "session id mismatch: expected {}, got {}",
                self.expected_session, system.session_id
            );

            return Normalized {
                events: Vec::new(),
                stop: Some(Stop::Reject(TurnEnd::new(
                    TurnEndStatus::Failed,
                    Some(error),
                ))),
            };
        }

        Normalized::events(vec![AdapterEvent::SessionStarted {
            native_session_id: NativeSessionId(system.session_id),
            model: system.model,
        }])
    }
}
