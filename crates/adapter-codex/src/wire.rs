use serde_json::{Value, json};
use zenro_contract::adapter::TurnRequest;
use zenro_contract::wire_repair::parse_lenient;

use crate::turn_policy::apply_controls;

pub const INITIALIZE_ID: u64 = 1;
pub const THREAD_ID: u64 = 2;
pub const TURN_ID: u64 = 3;
pub const INTERRUPT_ID: u64 = 4;

#[derive(Debug, PartialEq)]
pub enum Message {
    Response {
        id: Option<u64>,
        outcome: Result<Value, String>,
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

fn response_outcome(mut value: Value) -> Result<Value, String> {
    let Some(error) = value.get("error").filter(|error| !error.is_null()) else {
        return Ok(value
            .get_mut("result")
            .map(Value::take)
            .unwrap_or(Value::Null));
    };

    match error.get("message").and_then(Value::as_str) {
        Some(message) => Err(message.to_owned()),
        None => Err(error.to_string()),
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

pub fn initialize_line() -> String {
    let params = json!({
        "clientInfo": { "name": "zenro", "version": env!("CARGO_PKG_VERSION") },
        "capabilities": { "experimentalApi": false },
    });

    request_line(INITIALIZE_ID, "initialize", params)
}

pub fn thread_method(request: &TurnRequest) -> &'static str {
    if request.resume {
        "thread/resume"
    } else {
        "thread/start"
    }
}

/* resume model drops persisted provider and effort */
pub fn thread_line(request: &TurnRequest, reset_model: Option<&str>) -> String {
    let mut params = if request.resume {
        json!({ "threadId": request.native_session_id.0, "cwd": request.cwd })
    } else {
        json!({ "cwd": request.cwd })
    };

    if let (true, Some(model)) = (request.resume, reset_model) {
        params["model"] = Value::String(model.to_owned());
    }

    request_line(THREAD_ID, thread_method(request), params)
}

pub fn turn_line(thread_id: &str, request: &TurnRequest, model: Option<&str>) -> String {
    let mut params = json!({
        "threadId": thread_id,
        "input": [{ "type": "text", "text": request.text, "text_elements": [] }],
        "cwd": request.cwd,
        "clientUserMessageId": request.run_id.to_string(),
    });

    if let Some(model) = model {
        params["model"] = Value::String(model.to_owned());
    }

    apply_controls(&mut params, &request.controls);

    request_line(TURN_ID, "turn/start", params)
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
