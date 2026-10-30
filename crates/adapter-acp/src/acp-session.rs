use markhor_contract::adapter::TurnRequest;
use markhor_contract::run_end::RunNotice;
use markhor_contract::stderr_redact::redact_line;
use serde_json::{Value, json};

use crate::acp_call::{CallError, await_response};
use crate::acp_init::AgentCaps;
use crate::acp_io::Conn;
use crate::acp_timeouts::Timeouts;
use crate::acp_wire::METHOD_NOT_FOUND;

const NO_RESTORE_TEXT: &str = "This agent can't resume; the earlier conversation was not carried.";
/* ACP's resource-not-found */
const NOT_FOUND: i64 = -32002;

/* the agent's own session modes, as it reports them */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Modes {
    pub current: Option<String>,
    pub available: Vec<String>,
}

#[derive(Debug, PartialEq)]
pub struct Opened {
    pub session_id: String,
    pub current_model: Option<String>,
    pub models: Vec<String>,
    pub modes: Option<Modes>,
    pub lost: Option<RunNotice>,
}

#[derive(Debug, PartialEq)]
pub enum OpenError {
    Auth,
    Failed(String),
}

pub fn describe(call: &str, error: &CallError) -> String {
    match error {
        CallError::Rpc(rpc) => {
            let message: String = redact_line(&rpc.message).chars().take(300).collect();

            format!("{call} failed: {message} (code {})", rpc.code)
        }
        CallError::TimedOut => format!("{call} timed out"),
        CallError::Closed(Some(reason)) => format!("the agent closed during {call}: {reason}"),
        CallError::Closed(None) => format!("the agent exited during {call}"),
    }
}

pub fn restore_method(caps: &AgentCaps) -> Option<&'static str> {
    match (caps.load_session, caps.resume) {
        (true, _) => Some("session/load"),
        (false, true) => Some("session/resume"),
        (false, false) => None,
    }
}

/* only a missing session starts fresh */
pub fn session_unrestorable(error: &CallError) -> bool {
    let CallError::Rpc(rpc) = error else {
        return false;
    };
    let message = rpc.message.to_ascii_lowercase();

    rpc.code == NOT_FOUND
        || rpc.code == METHOD_NOT_FOUND
        || ["session not found", "unknown session", "no such session"]
            .iter()
            .any(|needle| message.contains(needle))
}

pub fn parse_models(response: &Value) -> (Option<String>, Vec<String>) {
    let models = response.get("models");
    let current = models
        .and_then(|models| models.get("currentModelId"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    let offered = models
        .and_then(|models| models.get("availableModels"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|model| model.get("modelId").and_then(Value::as_str))
        .map(str::to_owned)
        .collect();

    (current, offered)
}

/* present but unreadable still counts: it must not pass as no modes */
pub fn parse_modes(response: &Value) -> Option<Modes> {
    let modes = response.get("modes").filter(|modes| !modes.is_null())?;
    let text = |value: &Value| value.as_str().map(str::to_owned);

    Some(Modes {
        current: modes.get("currentModeId").and_then(text),
        available: modes
            .get("availableModes")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|mode| mode.get("id").and_then(text))
            .collect(),
    })
}

fn opened(session_id: String, response: &Value, lost: Option<RunNotice>) -> Opened {
    let (current_model, models) = parse_models(response);

    Opened {
        session_id,
        current_model,
        models,
        modes: parse_modes(response),
        lost,
    }
}

pub async fn open_session(
    conn: &mut Conn,
    caps: &AgentCaps,
    request: &TurnRequest,
    timeouts: &Timeouts,
) -> Result<Opened, OpenError> {
    let resume = request.resume.then(|| restore_method(caps));
    let Some(Some(method)) = resume else {
        let lost = resume.map(|_| RunNotice {
            kind: markhor_contract::run_end::NoticeKind::ContextLost,
            text: NO_RESTORE_TEXT.to_owned(),
        });

        return new_session(conn, &request.cwd, timeouts, lost).await;
    };
    let id = request.native_session_id.0.clone();
    let params = json!({ "sessionId": id, "cwd": request.cwd, "mcpServers": [] });
    let wait = match method {
        "session/load" => timeouts.session_load,
        _ => timeouts.session_new,
    };
    let sent = conn.request(method, &params);
    /* load replay is dropped, not shown */
    let restored = await_response(conn, sent, wait, |_, _| {}).await;

    match restored {
        Ok(response) => Ok(opened(id, &response, None)),
        Err(error) if error.is_auth_required() => Err(OpenError::Auth),
        Err(error) if session_unrestorable(&error) => {
            new_session(
                conn,
                &request.cwd,
                timeouts,
                Some(RunNotice::context_lost()),
            )
            .await
        }
        Err(error) => Err(OpenError::Failed(format!(
            "{} so the earlier session was kept; send again to retry",
            describe(method, &error)
        ))),
    }
}

async fn new_session(
    conn: &mut Conn,
    cwd: &str,
    timeouts: &Timeouts,
    lost: Option<RunNotice>,
) -> Result<Opened, OpenError> {
    let id = conn.request("session/new", &json!({ "cwd": cwd, "mcpServers": [] }));
    let reply = await_response(conn, id, timeouts.session_new, |_, _| {}).await;
    let response = match reply {
        Ok(response) => response,
        Err(error) if error.is_auth_required() => return Err(OpenError::Auth),
        Err(error) => return Err(OpenError::Failed(describe("session/new", &error))),
    };
    let Some(session_id) = response.get("sessionId").and_then(Value::as_str) else {
        return Err(OpenError::Failed(
            "session/new answered without a sessionId".to_owned(),
        ));
    };

    Ok(opened(session_id.to_owned(), &response, lost))
}

#[cfg(test)]
#[path = "acp-session-tests.rs"]
mod tests;
