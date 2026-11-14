use serde::Deserialize;
use serde_json::{Value, json};

pub const PARSE_ERROR: i64 = -32700;
pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
pub const INVALID_PARAMS: i64 = -32602;
pub const INTERNAL_ERROR: i64 = -32603;

#[derive(Debug, Deserialize)]
struct Envelope {
    jsonrpc: String,
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Option<Value>,
}

#[derive(Debug, PartialEq)]
pub enum Incoming {
    Request {
        id: Value,
        method: String,
        params: Value,
    },
    /* no id: answered with 202 and nothing else */
    Notification {
        method: String,
    },
}

/* batches are refused; the 2025-06 spec dropped them */
pub fn parse(body: &[u8]) -> Result<Incoming, Value> {
    let value: Value = serde_json::from_slice(body)
        .map_err(|_| error(Value::Null, PARSE_ERROR, "the body is not JSON"))?;

    if value.is_array() {
        return Err(error(
            Value::Null,
            INVALID_REQUEST,
            "batches are not supported",
        ));
    }

    let id_hint = value.get("id").cloned().unwrap_or(Value::Null);
    let envelope: Envelope = serde_json::from_value(value)
        .map_err(|_| error(id_hint, INVALID_REQUEST, "not a JSON-RPC request"))?;

    if envelope.jsonrpc != "2.0" {
        return Err(error(
            envelope.id.unwrap_or(Value::Null),
            INVALID_REQUEST,
            "jsonrpc must be 2.0",
        ));
    }

    let Some(id) = envelope.id else {
        return Ok(Incoming::Notification {
            method: envelope.method,
        });
    };

    Ok(Incoming::Request {
        id,
        method: envelope.method,
        params: envelope.params.unwrap_or_else(|| json!({})),
    })
}

pub fn result(id: Value, value: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": value })
}

pub fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/* tool failures ride in the result */
pub fn tool_result(text: String, is_error: bool) -> Value {
    json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
}

#[cfg(test)]
#[path = "mcp-rpc-tests.rs"]
mod tests;
