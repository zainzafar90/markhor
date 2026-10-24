use serde_json::Value;
use zenro_contract::adapter::{AdapterEvent, TurnRequest};
use zenro_contract::ids::NativeSessionId;

use crate::ending::TurnEnd;
use crate::wire::{
    INITIALIZE_ID, THREAD_ID, TURN_ID, initialized_line, interrupt_line, text_at, thread_line,
    thread_method, turn_line,
};

#[derive(Debug, PartialEq)]
pub enum Advance {
    Ignore,
    OpenThread(Vec<String>),
    StartTurn {
        started: Box<AdapterEvent>,
        line: String,
    },
    TurnAccepted,
    Reject(TurnEnd),
}

/* one thread, one turn, fixed request ids */
pub struct Session {
    request: TurnRequest,
    thread_id: Option<String>,
    turn_id: Option<String>,
    accepted: bool,
}

impl Session {
    pub fn new(request: TurnRequest) -> Self {
        Self {
            request,
            thread_id: None,
            turn_id: None,
            accepted: false,
        }
    }

    pub fn thread_id(&self) -> Option<&str> {
        self.thread_id.as_deref()
    }

    pub fn accepted(&self) -> bool {
        self.accepted
    }

    pub fn note_turn(&mut self, turn_id: &str) {
        if self.turn_id.is_none() && !turn_id.is_empty() {
            self.turn_id = Some(turn_id.to_owned());
        }
    }

    pub fn interrupt_line(&self) -> Option<String> {
        let (Some(thread), Some(turn)) = (&self.thread_id, &self.turn_id) else {
            return None;
        };

        Some(interrupt_line(thread, turn))
    }

    pub fn response(&mut self, id: Option<u64>, outcome: Result<Value, String>) -> Advance {
        let method = match id {
            Some(INITIALIZE_ID) => "initialize",
            Some(THREAD_ID) => thread_method(&self.request),
            Some(TURN_ID) => "turn/start",
            _ => {
                tracing::debug!(?id, ?outcome, "ignored codex response");

                return Advance::Ignore;
            }
        };

        let result = match outcome {
            Ok(result) => result,
            Err(error) => return reject(format!("codex {method} failed: {error}")),
        };

        match id {
            Some(INITIALIZE_ID) => {
                Advance::OpenThread(vec![initialized_line(), thread_line(&self.request)])
            }
            Some(THREAD_ID) => self.thread_opened(method, &result),
            _ => {
                self.note_turn(text_at(&result, "/turn/id"));
                self.accepted = true;

                Advance::TurnAccepted
            }
        }
    }

    fn thread_opened(&mut self, method: &str, result: &Value) -> Advance {
        let thread = text_at(result, "/thread/id");
        let asked = &self.request.native_session_id.0;

        if thread.is_empty() {
            return reject(format!("codex {method} returned no thread id"));
        }

        if self.request.resume && thread != asked {
            return reject(format!(
                "thread id mismatch: expected {asked}, got {thread}"
            ));
        }

        let model = match &self.request.model {
            Some(model) => model.clone(),
            None => text_at(result, "/model").to_owned(),
        };

        self.thread_id = Some(thread.to_owned());

        Advance::StartTurn {
            started: Box::new(AdapterEvent::SessionStarted {
                native_session_id: NativeSessionId(thread.to_owned()),
                model,
            }),
            line: turn_line(thread, &self.request),
        }
    }
}

fn reject(error: String) -> Advance {
    Advance::Reject(TurnEnd::failed(error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use zenro_contract::chat_settings::Subagents;
    use zenro_contract::ids::RunId;

    fn session(resume: bool) -> Session {
        Session::new(TurnRequest {
            run_id: RunId::new_v7(),
            cwd: "/".into(),
            text: "hi".into(),
            model: None,
            native_session_id: NativeSessionId("0190f0a0-0000-7000-8000-000000000001".into()),
            resume,
            references: Vec::new(),
            subagents: Subagents::On,
        })
    }

    #[test]
    fn a_fresh_thread_reports_the_id_codex_picked() {
        let mut session = session(false);
        let result = json!({ "thread": { "id": "codex-own" }, "model": "gpt-5" });

        let Advance::StartTurn { started, .. } = session.response(Some(THREAD_ID), Ok(result))
        else {
            panic!("turn not started");
        };

        assert_eq!(
            *started,
            AdapterEvent::SessionStarted {
                native_session_id: NativeSessionId("codex-own".into()),
                model: "gpt-5".into(),
            }
        );
    }

    #[test]
    fn handshake_errors_and_foreign_resumes_are_rejected() {
        let mut resumed = session(true);
        let foreign = json!({ "thread": { "id": "someone-else" } });

        let mismatch = resumed.response(Some(THREAD_ID), Ok(foreign));
        let refused = resumed.response(Some(THREAD_ID), Err("no rollout".into()));

        assert!(matches!(mismatch, Advance::Reject(end) if end.error.is_some()));
        assert_eq!(
            refused,
            Advance::Reject(TurnEnd::failed("codex thread/resume failed: no rollout"))
        );
    }

    #[test]
    fn interrupt_needs_both_ids() {
        let mut session = session(false);

        assert!(session.interrupt_line().is_none());

        session.response(Some(THREAD_ID), Ok(json!({ "thread": { "id": "th" } })));
        session.response(Some(TURN_ID), Ok(json!({ "turn": { "id": "tu" } })));

        let line: Value = serde_json::from_str(&session.interrupt_line().unwrap()).unwrap();

        assert_eq!(line["method"], "turn/interrupt");
        assert_eq!(line["params"], json!({ "threadId": "th", "turnId": "tu" }));
    }
}
