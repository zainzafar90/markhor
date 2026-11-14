use std::str::FromStr;
use std::sync::{Mutex, PoisonError};

use markhor_contract::block::ConversationList;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, ProjectId};
use markhor_contract::project::ProjectList;
use markhor_contract::reply::{EnvironmentInfo, ErrorCode, ErrorReply};
use markhor_contract::todo_list::TodoListReply;
use markhor_contract::turn_diff::TurnList;
use markhor_contract::write::ApprovalDecisionBody;
use serde::Serialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

use crate::demo::demo_actions::{self as act, Rejection};
use crate::demo::demo_choices::{bases, models};
use crate::demo::demo_scenario::build;
use crate::demo::demo_state::DemoState;
use crate::diff::diff_demo::demo_diff;
use crate::ffi::ffi_error::CoreError;
use crate::files::files_demo::{demo_file, demo_files};
use crate::pages::pages_demo;
use crate::session::session_clock::now_ms;
use crate::wire::wire_request::{Method, Reply, Request};

pub struct DemoServer {
    state: Mutex<DemoState>,
}

fn reply<T: Serialize>(value: &T) -> Reply {
    let body = serde_json::to_string(value).unwrap_or_default();

    Reply {
        status: 200,
        body,
        retry_after_ms: None,
    }
}

fn rejection(state: &DemoState, (code, message): Rejection) -> Reply {
    let error = ErrorReply {
        environment_id: Some(state.environment_id),
        error: code,
        message: message.to_owned(),
        detail: None,
        reset_at: None,
    };

    Reply {
        status: code.http_status(),
        body: serde_json::to_string(&error).unwrap_or_default(),
        retry_after_ms: None,
    }
}

fn chat_id(text: &str) -> Result<ConversationId, Rejection> {
    Uuid::from_str(text)
        .map(ConversationId)
        .map_err(|_| (ErrorCode::Invalid, "bad id"))
}

fn body<T: DeserializeOwned>(request: &Request) -> Result<T, Rejection> {
    let text = request.body.as_deref().unwrap_or_default();

    serde_json::from_str(text).map_err(|_| (ErrorCode::Invalid, "bad body"))
}

fn read(state: &DemoState, parts: &[&str], query: &str) -> Result<Reply, Rejection> {
    let environment_id = state.environment_id;

    match parts {
        ["v1", "environment"] => Ok(reply(&EnvironmentInfo {
            environment_id,
            journal_generation: state.journal_generation,
            seq: state.seq,
            harnesses: vec![Harness::Claude, Harness::Codex, Harness::Opencode],
            steer_harnesses: Vec::new(),
            reference_harnesses: None,
            acp_agents: Vec::new(),
            machine_name: None,
            home_dir: None,
        })),
        ["v1", "conversations"] => Ok(reply(&ConversationList {
            environment_id,
            conversations: state.chats.clone(),
        })),
        ["v1", "projects"] => Ok(reply(&ProjectList {
            environment_id,
            projects: state.projects.clone(),
            next_cursor: None,
        })),
        ["v1", "usage", "limits"] => Ok(reply(&state.limits)),
        ["v1", "models"] => Ok(reply(&models(environment_id))),
        ["v1", "projects", id, "bases"] => {
            let project =
                ProjectId(Uuid::from_str(id).map_err(|_| (ErrorCode::Invalid, "bad id"))?);

            bases(state, project).map(|list| reply(&list))
        }
        ["v1", "conversations", id, "blocks"] => {
            let page = state
                .pages
                .get(&chat_id(id)?)
                .ok_or((ErrorCode::NotFound, "no such chat"))?;

            Ok(reply(page))
        }
        ["v1", "conversations", id, "todos"] => {
            let conversation_id = chat_id(id)?;
            let items = state
                .todos
                .get(&conversation_id)
                .cloned()
                .unwrap_or_default();

            Ok(reply(&TodoListReply {
                environment_id,
                conversation_id,
                seq: 0,
                items,
                explanation: None,
            }))
        }
        ["v1", "conversations", id, "diff"] => Ok(reply(&demo_diff(environment_id, chat_id(id)?))),
        ["v1", "conversations", _, "files"] => Ok(reply(&demo_files(environment_id))),
        ["v1", "conversations", _, "file"] => {
            let path = query.strip_prefix("path=").unwrap_or_default();

            demo_file(environment_id, path)
                .map(|file| reply(&file))
                .ok_or((ErrorCode::NotFound, "no such file"))
        }
        ["v1", "conversations", id, "turns"] => {
            let conversation_id = chat_id(id)?;
            let turns = state
                .turns
                .get(&conversation_id)
                .cloned()
                .unwrap_or_default();

            Ok(reply(&TurnList {
                environment_id,
                conversation_id,
                turns,
            }))
        }
        _ => Err((ErrorCode::NotFound, "no such route")),
    }
}

fn write(state: &mut DemoState, request: &Request, parts: &[&str]) -> Result<Reply, Rejection> {
    match parts {
        ["v1", "approvals", id, "decision"] => {
            let decision = body::<ApprovalDecisionBody>(request)?.decision;

            act::decide(state, id, decision).map(|done| reply(&done))
        }
        ["v1", "questions", id, "answer"] => {
            act::answer(state, id, &body(request)?).map(|done| reply(&done))
        }
        ["v1", "conversations"] => {
            crate::demo::demo_create::create(state, &body(request)?).map(|done| reply(&done))
        }
        ["v1", "conversations", id, "commands"] => {
            act::interrupt(state, chat_id(id)?, &body(request)?).map(|done| reply(&done))
        }
        ["v1", "conversations", id, "marks"] => {
            act::mark(state, chat_id(id)?, &body(request)?).map(|done| reply(&done))
        }
        ["v1", "conversations", _, "pages"] => {
            pages_demo::open(&body(request)?).map(|done| reply(&done))
        }
        ["v1", "pages", link, "renew"] => pages_demo::renew(link).map(|done| reply(&done)),
        _ => Err((ErrorCode::NotFound, "no such route")),
    }
}

impl DemoServer {
    pub fn new() -> Result<Self, CoreError> {
        Ok(Self {
            state: Mutex::new(build(now_ms())?),
        })
    }

    pub fn handle(&self, request: &Request) -> Reply {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let path = request.path.split('?').next().unwrap_or_default();
        let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();

        let outcome = match request.method {
            Method::Get => read(
                &state,
                &parts,
                request.path.split_once('?').map_or("", |(_, q)| q),
            ),
            Method::Post => write(&mut state, request, &parts),
            Method::Put => Err((ErrorCode::NotFound, "no such route")),
        };

        outcome.unwrap_or_else(|failure| rejection(&state, failure))
    }
}
