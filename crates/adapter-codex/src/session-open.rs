use markhor_contract::adapter::{AdapterEvent, TurnRequest};
use markhor_contract::agent_controls::PlanMode;
use markhor_contract::ids::NativeSessionId;
use markhor_contract::run_end::RunNotice;
use serde_json::Value;

use super::{Advance, EffortReset, Session, reject};
use crate::wire::{initialize_line, text_at};

/* what a parked process's next turn needs */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveThread {
    pub id: String,
    /* sent on turn/start, like the first turn */
    pub model: Option<String>,
    pub reported_model: String,
    /* may name a collaboration mode */
    pub holds_mode: bool,
}

impl Session {
    /* a new model rides this turn/start */
    pub fn warm(request: TurnRequest, thread: LiveThread) -> Self {
        let plans = request.controls.plan == PlanMode::On;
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
                holds_mode: thread.holds_mode || plans,
            }),
            turn_id: None,
            accepted: false,
            unarchived: false,
            fresh: false,
            effort: EffortReset::Unneeded,
        }
    }

    pub(super) fn thread_opened(&mut self, method: &str, result: &Value) -> Advance {
        let thread = text_at(result, "/thread/id");
        let asked = &self.request.native_session_id.0;

        if thread.is_empty() {
            return reject(format!("codex {method} returned no thread id"));
        }

        if self.request.cut.is_some() && thread == asked {
            return reject("codex thread/fork returned the thread it forked".to_owned());
        }

        let forked = self.request.cut.is_some();

        if self.request.resume && !self.fresh && !forked && thread != asked {
            return reject(format!(
                "thread id mismatch: expected {asked}, got {thread}"
            ));
        }

        let reported_model = match &self.model {
            Some(model) => model.clone(),
            None => text_at(result, "/model").to_owned(),
        };

        self.opened = Some(LiveThread {
            id: thread.to_owned(),
            model: self.model.clone(),
            reported_model,
            holds_mode: self.holds_mode(),
        });

        if self.keeps_effort(result) {
            return self.ask_default_effort();
        }

        self.opening()
    }

    /* a resumed thread may still hold plan mode */
    fn holds_mode(&self) -> bool {
        self.request.resume || self.request.controls.plan == PlanMode::On
    }

    pub fn opened(&self) -> Option<&LiveThread> {
        self.opened.as_ref()
    }

    pub fn opening(&self) -> Advance {
        let Some(thread) = &self.opened else {
            return Advance::OpenThread(vec![initialize_line()]);
        };

        let line = match self.first_line(thread) {
            Ok(line) => line,
            Err(error) => return reject(error),
        };
        let notice = self
            .fresh
            .then(|| AdapterEvent::Notice(RunNotice::context_lost()));
        let started = AdapterEvent::SessionStarted {
            native_session_id: NativeSessionId(thread.id.clone()),
            model: thread.reported_model.clone(),
        };

        Advance::StartTurn {
            started: notice.into_iter().chain([started]).collect(),
            line,
        }
    }
}
