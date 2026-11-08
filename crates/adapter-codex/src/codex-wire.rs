/* ported from T3 Code (MIT): apps/server/src/provider/CodexProvider.ts */
use markhor_contract::adapter::TurnRequest;
use markhor_contract::wire_repair::parse_lenient;
use serde_json::{Value, json};

use crate::rpc_error::RpcError;
use crate::thread_config::thread_config;

pub const INITIALIZE_ID: u64 = 1;
pub const THREAD_ID: u64 = 2;
pub const TURN_ID: u64 = 3;
pub const INTERRUPT_ID: u64 = 4;

#[derive(Debug, PartialEq)]
pub enum Message {
    Response {
        id: Option<u64>,
        outcome: Result<Value, RpcError>,
    },
    Notification {
        method: String,
        params: Value,
    },
    ServerRequest {
        id: Value,
        method: String,
        params: Value,
    },
}

/* Ok(None): valid JSON, not JSON-RPC */
pub fn parse_message(line: &str) -> Result<Option<Message>, serde_json::Error> {
    let mut value = parse_lenient(line)?;

    let params = value
        .get_mut("params")
        .map(Value::take)
        .unwrap_or(Value::Null);
    let method = value
        .get("method")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let id = value.get_mut("id").map(Value::take);

    let message = match (id, method) {
        (Some(id), Some(method)) => Message::ServerRequest { id, method, params },
        (None, Some(method)) => Message::Notification { method, params },
        (Some(id), None) => Message::Response {
            id: id.as_u64(),
            outcome: response_outcome(value),
        },
        (None, None) => return Ok(None),
    };

    Ok(Some(message))
}

fn response_outcome(mut value: Value) -> Result<Value, RpcError> {
    let Some(error) = value.get("error").filter(|error| !error.is_null()) else {
        return Ok(value
            .get_mut("result")
            .map(Value::take)
            .unwrap_or(Value::Null));
    };

    let code = error.get("code").and_then(Value::as_i64);

    match error.get("message").and_then(Value::as_str) {
        Some(message) => Err(RpcError::new(code, message)),
        None => Err(RpcError::new(code, error.to_string())),
    }
}

pub fn native_id(id: &Value) -> String {
    match id.as_str() {
        Some(text) => text.to_owned(),
        None => id.to_string(),
    }
}

pub fn text_at<'a>(value: &'a Value, pointer: &str) -> &'a str {
    value.pointer(pointer).and_then(Value::as_str).unwrap_or("")
}

pub fn request_line(id: u64, method: &str, params: Value) -> String {
    json!({ "id": id, "method": method, "params": params }).to_string()
}

pub fn initialized_line() -> String {
    json!({ "method": "initialized" }).to_string()
}

pub fn reply_line(id: &Value, result: Value) -> String {
    json!({ "id": id, "result": result }).to_string()
}

pub fn error_reply_line(id: &Value, code: i64, message: &str) -> String {
    json!({ "id": id, "error": { "code": code, "message": message } }).to_string()
}

/* plan mode needs the experimental API */
pub fn initialize_line() -> String {
    let params = json!({
        "clientInfo": { "name": "markhor", "version": env!("CARGO_PKG_VERSION") },
        "capabilities": { "experimentalApi": true },
    });

    request_line(INITIALIZE_ID, "initialize", params)
}

pub fn thread_method(request: &TurnRequest) -> &'static str {
    match (request.resume, &request.cut) {
        (true, Some(_)) => "thread/fork",
        (true, None) => "thread/resume",
        (false, _) => "thread/start",
    }
}

/* a cut forks through its last kept turn */
fn resume_params(request: &TurnRequest) -> Value {
    let mut params = json!({
        "threadId": request.native_session_id.0,
        "cwd": request.cwd,
        "excludeTurns": true,
    });
    let kept = request.cut.as_ref().and_then(|cut| cut.keep_until.as_ref());

    if let Some(turn) = kept {
        params["lastTurnId"] = Value::String(turn.clone());
    }

    params
}

/* resume model drops persisted provider and effort */
pub fn thread_line(request: &TurnRequest, reset_model: Option<&str>) -> String {
    let mut params = if request.resume {
        resume_params(request)
    } else {
        json!({ "cwd": request.cwd })
    };

    if let (true, Some(model)) = (request.resume, reset_model) {
        params["model"] = Value::String(model.to_owned());
    }

    if let Some(config) = thread_config(&request.spawn) {
        params["config"] = config;
    }

    request_line(THREAD_ID, thread_method(request), params)
}

/* read-only: history with every item */
pub fn thread_read_line(thread_id: &str) -> String {
    let params = json!({ "threadId": thread_id, "includeTurns": true });

    request_line(THREAD_ID, "thread/read", params)
}

pub fn interrupt_line(thread_id: &str, turn_id: &str) -> String {
    let params = json!({ "threadId": thread_id, "turnId": turn_id });

    request_line(INTERRUPT_ID, "turn/interrupt", params)
}
