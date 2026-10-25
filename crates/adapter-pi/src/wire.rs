use serde_json::{Value, json};
use zenro_contract::wire_repair::parse_lenient;

pub const STATE_ID: &str = "zenro-state";
pub const COMMANDS_ID: &str = "zenro-commands";
pub const PROMPT_ID: &str = "zenro-prompt";
pub const STATS_ID: &str = "zenro-stats";
pub const CLEAR_ID: &str = "zenro-clear";
pub const ABORT_ID: &str = "zenro-abort";

/* JSONL records, not JSON-RPC */
#[derive(Debug, PartialEq)]
pub enum Frame {
    Response {
        id: String,
        outcome: Result<Value, String>,
    },
    Dialog(Value),
    Event {
        kind: String,
        body: Value,
    },
}

pub fn parse_frame(line: &str) -> Result<Frame, serde_json::Error> {
    let body = parse_lenient(line)?;
    let kind = text_at(&body, "/type").to_owned();

    let frame = match kind.as_str() {
        "response" => Frame::Response {
            id: text_at(&body, "/id").to_owned(),
            outcome: response_outcome(body),
        },
        "extension_ui_request" => Frame::Dialog(body),
        _ => Frame::Event { kind, body },
    };

    Ok(frame)
}

fn response_outcome(mut body: Value) -> Result<Value, String> {
    if body.get("success").and_then(Value::as_bool) == Some(true) {
        return Ok(body.get_mut("data").map(Value::take).unwrap_or(Value::Null));
    }

    match body.get("error").and_then(Value::as_str) {
        Some(error) => Err(error.to_owned()),
        None => Err("command failed".to_owned()),
    }
}

pub fn text_at<'a>(value: &'a Value, pointer: &str) -> &'a str {
    value.pointer(pointer).and_then(Value::as_str).unwrap_or("")
}

pub fn command_line(id: &str, kind: &str) -> String {
    json!({ "id": id, "type": kind }).to_string()
}

/* followUp: a busy pi queues instead of refusing */
pub fn prompt_line(text: &str, images: Vec<Value>) -> String {
    let mut line = json!({
        "id": PROMPT_ID,
        "type": "prompt",
        "message": text,
        "streamingBehavior": "followUp",
    });

    if !images.is_empty() {
        line["images"] = Value::Array(images);
    }

    line.to_string()
}

/* id-less, as T3 sends it */
pub fn steer_line(text: &str) -> String {
    /* steers must never start an idle run */
    json!({ "type": "steer", "message": text }).to_string()
}

pub fn dialog_value_line(id: &Value, value: &str) -> String {
    json!({ "type": "extension_ui_response", "id": id, "value": value }).to_string()
}

pub fn dialog_confirm_line(id: &Value, confirmed: bool) -> String {
    json!({ "type": "extension_ui_response", "id": id, "confirmed": confirmed }).to_string()
}

pub fn dialog_cancel_line(id: &Value) -> String {
    json!({ "type": "extension_ui_response", "id": id, "cancelled": true }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn responses_split_success_from_failure() {
        let ok = parse_frame(r#"{"id":"a","type":"response","success":true,"data":{"x":1}}"#);
        let failed = parse_frame(r#"{"id":"b","type":"response","success":false,"error":"no"}"#);
        let bare = parse_frame(r#"{"type":"response","command":"parse","success":false}"#);

        assert_eq!(
            ok.unwrap(),
            Frame::Response {
                id: "a".into(),
                outcome: Ok(json!({ "x": 1 }))
            }
        );
        assert_eq!(
            failed.unwrap(),
            Frame::Response {
                id: "b".into(),
                outcome: Err("no".into())
            }
        );
        assert!(matches!(bare.unwrap(), Frame::Response { id, outcome: Err(_) } if id.is_empty()));
    }

    #[test]
    fn dialogs_and_events_keep_their_body() {
        let dialog = parse_frame(r#"{"type":"extension_ui_request","id":"d","method":"confirm"}"#);
        let event = parse_frame("{\"type\":\"message_update\",\"text\":\"a\u{2028}b\"}");

        assert!(matches!(dialog.unwrap(), Frame::Dialog(body) if body["id"] == "d"));
        assert!(matches!(event.unwrap(), Frame::Event { kind, .. } if kind == "message_update"));
        assert!(parse_frame("not json").is_err());
    }
}
