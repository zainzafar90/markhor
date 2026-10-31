use markhor_contract::usage::TokenCounts;
use markhor_contract::wire_repair::parse_lenient;
use serde_json::Value;

use crate::cursor_usage::counts_of;

/* one stream-json line: Cursor's `type` and `subtype` fields */
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    /* empty when the line names none */
    pub session: String,
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Init {
        model: String,
    },
    Assistant {
        text: String,
    },
    /* a reasoning delta; the completed marker is Ignored */
    Thinking {
        text: String,
    },
    ToolStarted {
        id: String,
        tool: Value,
    },
    ToolDone {
        id: String,
        tool: Value,
    },
    Result {
        is_error: bool,
        text: String,
        usage: Option<TokenCounts>,
    },
    /* user echo and kinds this adapter does not read */
    Ignored,
}

pub fn text_at<'a>(value: &'a Value, pointer: &str) -> &'a str {
    value.pointer(pointer).and_then(Value::as_str).unwrap_or("")
}

/* None: not a JSON object, so not a frame */
pub fn parse_frame(line: &str) -> Option<Frame> {
    let body = parse_lenient(line).ok().filter(Value::is_object)?;
    let session = text_at(&body, "/session_id").to_owned();

    let kind = match (text_at(&body, "/type"), text_at(&body, "/subtype")) {
        ("system", "init") => Kind::Init {
            model: text_at(&body, "/model").to_owned(),
        },
        ("assistant", _) => Kind::Assistant {
            text: assistant_text(&body),
        },
        ("thinking", "delta") => Kind::Thinking {
            text: text_at(&body, "/text").to_owned(),
        },
        ("tool_call", "started") => Kind::ToolStarted {
            id: text_at(&body, "/call_id").to_owned(),
            tool: body["tool_call"].clone(),
        },
        ("tool_call", "completed") => Kind::ToolDone {
            id: text_at(&body, "/call_id").to_owned(),
            tool: body["tool_call"].clone(),
        },
        ("result", subtype) => Kind::Result {
            is_error: body["is_error"].as_bool().unwrap_or(false) || subtype != "success",
            text: result_text(&body),
            usage: counts_of(&body),
        },
        _ => Kind::Ignored,
    };

    Some(Frame { session, kind })
}

fn assistant_text(body: &Value) -> String {
    let blocks = body.pointer("/message/content").and_then(Value::as_array);

    blocks
        .into_iter()
        .flatten()
        .filter(|block| text_at(block, "/type") == "text")
        .map(|block| text_at(block, "/text"))
        .collect()
}

fn result_text(body: &Value) -> String {
    match text_at(body, "/result") {
        "" => text_at(body, "/error").to_owned(),
        text => text.to_owned(),
    }
}

#[cfg(test)]
#[path = "wire-tests.rs"]
mod tests;
