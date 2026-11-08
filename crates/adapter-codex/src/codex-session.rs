use markhor_contract::adapter::{AdapterEvent, TurnRequest};
use serde_json::Value;

#[path = "session-effort.rs"]
mod effort;
#[path = "session-open.rs"]
mod open;
#[path = "resume-lost.rs"]
mod recover;

use effort::EffortReset;
pub use open::LiveThread;
use recover::UNARCHIVE_ID;
pub use recover::thread_missing;

use crate::codex_version::outdated;
use crate::ending::TurnEnd;
use crate::model_reset::{
    CONFIG_READ_ID, MAX_LIST_PAGES, MODEL_LIST_ID, ResetStep, config_read_line, configured_model,
    listed_default, model_list_line,
};
use crate::rpc_error::RpcError;
use crate::turn_input::{COMPACT_METHOD, REVIEW_METHOD, command_line, reviews, turn_line};
use crate::wire::{
    INITIALIZE_ID, THREAD_ID, TURN_ID, initialized_line, interrupt_line, text_at, thread_line,
    thread_method,
};

#[derive(Debug, PartialEq)]
pub enum Advance {
    Ignore,
    OpenThread(Vec<String>),
    StartTurn {
        started: Vec<AdapterEvent>,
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
    unarchived: bool,
    /* resume lost the thread; a new one replaced */
    fresh: bool,
    effort: EffortReset,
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
            unarchived: false,
            fresh: false,
            effort: EffortReset::Unneeded,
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

    /* compaction and review are turns of their own */
    fn first_line(&self, thread: &LiveThread) -> Result<String, String> {
        if let Some(line) = command_line(&self.request, &thread.id) {
            return Ok(line);
        }

        let effort = self.effort.effort();

        turn_line(thread, &self.request, self.model.as_deref(), effort)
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

    pub fn response(&mut self, id: Option<u64>, outcome: Result<Value, RpcError>) -> Advance {
        let method = match id {
            Some(INITIALIZE_ID) => "initialize",
            Some(THREAD_ID) if self.fresh => "thread/start",
            Some(THREAD_ID) => thread_method(&self.request),
            Some(UNARCHIVE_ID) => "thread/unarchive",
            Some(TURN_ID) if self.compacts() => COMPACT_METHOD,
            Some(TURN_ID) if reviews(&self.request) => REVIEW_METHOD,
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
            Err(error) if id == Some(THREAD_ID) && self.request.resume && !self.fresh => {
                return self.resume_failed(error.message);
            }
            Err(error) => return reject(format!("codex {method} failed: {error}")),
        };

        if let (Some(INITIALIZE_ID), Some(error)) = (id, outdated(&result)) {
            return reject(error);
        }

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
            Some(CONFIG_READ_ID) if self.effort.asking() => self.effort_configured(&result),
            Some(MODEL_LIST_ID) if self.effort.asking() => self.effort_listed(&result),
            Some(CONFIG_READ_ID) => match configured_model(&result) {
                Some(model) => self.open_on(model),
                None => Advance::OpenThread(vec![model_list_line(None)]),
            },
            Some(MODEL_LIST_ID) => self.listed(&result),
            Some(UNARCHIVE_ID) => self.resume_again(),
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
}

pub(crate) fn reject(error: String) -> Advance {
    Advance::Reject(TurnEnd::failed(error))
}
