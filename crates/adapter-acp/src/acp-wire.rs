use serde_json::{Value, json};

pub const METHOD_NOT_FOUND: i64 = -32601;
pub const AUTH_REQUIRED: i64 = -32000;
pub const INVALID_PARAMS: i64 = -32602;

#[derive(Debug, Clone, PartialEq)]
pub struct RpcError {
    pub code: i64,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Incoming {
    Response {
        id: u64,
        result: Result<Value, RpcError>,
    },
    Request {
        id: Value,
        method: String,
        params: Value,
    },
    Notification {
        method: String,
        params: Value,
    },
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum WireError {
    #[error("not JSON")]
    NotJson,
    #[error("not a JSON-RPC message: {0}")]
    NotRpc(&'static str),
}

pub fn parse_line(line: &str) -> Result<Incoming, WireError> {
    let value: Value = serde_json::from_str(line).map_err(|_| WireError::NotJson)?;

    if value.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Err(WireError::NotRpc("jsonrpc is not 2.0"));
    }

    let method = value.get("method").and_then(Value::as_str);
    let id = value.get("id").filter(|id| !id.is_null());
    let params = value.get("params").cloned().unwrap_or(Value::Null);

    match (method, id) {
        (Some(_), Some(id)) if !(id.is_string() || id.is_number()) => {
            Err(WireError::NotRpc("request id is not a string or number"))
        }
        (Some(method), Some(id)) => Ok(Incoming::Request {
            id: id.clone(),
            method: method.to_owned(),
            params,
        }),
        (Some(method), None) => Ok(Incoming::Notification {
            method: method.to_owned(),
            params,
        }),
        (None, Some(id)) => response(&value, id),
        (None, None) => Err(WireError::NotRpc("no method and no id")),
    }
}

fn response(value: &Value, id: &Value) -> Result<Incoming, WireError> {
    let id = id
        .as_u64()
        .ok_or(WireError::NotRpc("response id is not a number"))?;

    if let Some(error) = value.get("error") {
        return Ok(Incoming::Response {
            id,
            result: Err(RpcError {
                code: error.get("code").and_then(Value::as_i64).unwrap_or(0),
                message: error
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
            }),
        });
    }

    match value.get("result") {
        Some(result) => Ok(Incoming::Response {
            id,
            result: Ok(result.clone()),
        }),
        None => Err(WireError::NotRpc("response has no result and no error")),
    }
}

pub fn request_line(id: u64, method: &str, params: &Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }).to_string()
}

pub fn notification_line(method: &str, params: &Value) -> String {
    json!({ "jsonrpc": "2.0", "method": method, "params": params }).to_string()
}

pub fn result_line(id: &Value, result: &Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}

pub fn error_line(id: &Value, code: i64, message: &str) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } }).to_string()
}

#[cfg(test)]
#[path = "acp-wire-tests.rs"]
mod tests;
