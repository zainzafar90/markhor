use serde_json::{Value, json};
use zenro_contract::adapter::{AdapterEvent, TurnRequest};

#[path = "session-open.rs"]
mod open;

pub use open::LiveThread;

use crate::ending::TurnEnd;
use crate::model_reset::{
    CONFIG_READ_ID, MAX_LIST_PAGES, MODEL_LIST_ID, ResetStep, config_read_line, configured_model,
    listed_default, model_list_line,
};
use crate::wire::{
    INITIALIZE_ID, THREAD_ID, TURN_ID, initialized_line, interrupt_line, request_line, text_at,
    thread_line, thread_method, turn_line,
};

const COMPACT_METHOD: &str = "thread/compact/start";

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
    /* Default resumes resolve one: persisted settings lose */
    model: Option<String>,
    pages: usize,
    opened: Option<LiveThread>,
    turn_id: Option<String>,
    accepted: bool,
}

impl Session {
    pub fn new(request: TurnRequest) -> Self {
        Self {
            model: request.model.clone(),
            request,
            pages: 0,
            opened: None,
            turn_id: None,
            accepted: false,
        }
    }

    pub fn thread_id(&self) -> Option<&str> {
        self.opened.as_ref().map(|thread| thread.id.as_str())
    }

    pub fn turn_id(&self) -> Option<&str> {
        self.turn_id.as_deref()
    }

    pub fn accepted(&self) -> bool {
        self.accepted
    }

    pub fn compacts(&self) -> bool {
        self.request.compacts()
    }

    /* compaction runs as a turn of its own */
    fn first_line(&self, thread: &str) -> String {
        if self.compacts() {
            return request_line(TURN_ID, COMPACT_METHOD, json!({ "threadId": thread }));
        }

        turn_line(thread, &self.request, self.model.as_deref())
    }

    pub fn note_turn(&mut self, turn_id: &str) {
        if self.turn_id.is_none() && !turn_id.is_empty() {
            self.turn_id = Some(turn_id.to_owned());
        }
    }

    pub fn interrupt_line(&self) -> Option<String> {
        let (Some(thread), Some(turn)) = (self.thread_id(), &self.turn_id) else {
            return None;
        };

        Some(interrupt_line(thread, turn))
    }

    pub fn response(&mut self, id: Option<u64>, outcome: Result<Value, String>) -> Advance {
        let method = match id {
            Some(INITIALIZE_ID) => "initialize",
            Some(THREAD_ID) => thread_method(&self.request),
            Some(TURN_ID) if self.compacts() => COMPACT_METHOD,
            Some(TURN_ID) => "turn/start",
            Some(CONFIG_READ_ID) => "config/read",
            Some(MODEL_LIST_ID) => "model/list",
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
            Some(INITIALIZE_ID) if self.request.resume && self.model.is_none() => {
                Advance::OpenThread(vec![
                    initialized_line(),
                    config_read_line(&self.request.cwd),
                ])
            }
            Some(INITIALIZE_ID) => {
                Advance::OpenThread(vec![initialized_line(), thread_line(&self.request, None)])
            }
            Some(CONFIG_READ_ID) => match configured_model(&result) {
                Some(model) => self.open_on(model),
                None => Advance::OpenThread(vec![model_list_line(None)]),
            },
            Some(MODEL_LIST_ID) => self.listed(&result),
            Some(THREAD_ID) => self.thread_opened(method, &result),
            /* compaction names its turn in turn/started */
            _ => {
                if !self.compacts() {
                    self.note_turn(text_at(&result, "/turn/id"));
                }

                self.accepted = true;

                Advance::TurnAccepted
            }
        }
    }

    /* only a Default reset overrides the resume */
    fn open_on(&mut self, model: String) -> Advance {
        let line = thread_line(&self.request, Some(&model));

        self.model = Some(model);

        Advance::OpenThread(vec![line])
    }

    fn listed(&mut self, page: &Value) -> Advance {
        self.pages += 1;

        match listed_default(page) {
            ResetStep::Use(model) => self.open_on(model),
            ResetStep::NextPage(cursor) if self.pages < MAX_LIST_PAGES => {
                Advance::OpenThread(vec![model_list_line(Some(&cursor))])
            }
            ResetStep::NextPage(_) | ResetStep::NoDefault => {
                reject("codex model/list named no default to reset to".to_owned())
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

        let reported_model = match &self.model {
            Some(model) => model.clone(),
            None => text_at(result, "/model").to_owned(),
        };

        self.opened = Some(LiveThread {
            id: thread.to_owned(),
            model: self.model.clone(),
            reported_model,
        });

        self.opening()
    }
}

fn reject(error: String) -> Advance {
    Advance::Reject(TurnEnd::failed(error))
}
