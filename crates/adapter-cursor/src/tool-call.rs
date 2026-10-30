use serde_json::Value;

use crate::wire::text_at;

/* a tool's input or output past this is cut */
const MAX_TEXT: usize = 32 * 1024;
const CUT_MARK: &str = "\n[output cut]";

/* Cursor names a tool by the one key of tool_call */
pub fn tool_name(tool: &Value) -> String {
    let Some(key) = tool_key(tool) else {
        return "tool".to_owned();
    };

    match key.strip_suffix("ToolCall").unwrap_or(key) {
        "shell" => "bash".to_owned(),
        "semSearch" => "search".to_owned(),
        other => other.to_owned(),
    }
}

pub fn tool_input(tool: &Value) -> String {
    let args = tool_key(tool)
        .and_then(|key| tool.get(key))
        .and_then(|call| call.get("args"));

    cut(args.map_or_else(|| tool.to_string(), Value::to_string))
}

/* (is_error, text) from the call's result oneof */
pub fn tool_outcome(tool: &Value) -> (bool, String) {
    let result = tool_key(tool)
        .and_then(|key| tool.get(key))
        .and_then(|call| call.get("result"))
        .and_then(Value::as_object);
    let Some((kind, body)) = result.and_then(|result| result.iter().next()) else {
        return (false, String::new());
    };

    (kind != "success", cut(result_text(body)))
}

fn tool_key(tool: &Value) -> Option<&str> {
    let object = tool.as_object()?;

    match object.len() {
        1 => object.keys().next().map(String::as_str),
        _ => None,
    }
}

fn result_text(body: &Value) -> String {
    for field in ["content", "stdout", "output", "message", "error", "stderr"] {
        let text = text_at(body, &format!("/{field}"));

        if text.is_empty() {
            continue;
        }

        return match text_at(body, "/stderr") {
            "" => text.to_owned(),
            stderr if stderr == text => text.to_owned(),
            stderr => format!("{text}\n{stderr}"),
        };
    }

    match body {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn cut(mut text: String) -> String {
    if text.len() <= MAX_TEXT {
        return text;
    }

    let mut end = MAX_TEXT;

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    text.truncate(end);
    text.push_str(CUT_MARK);

    text
}

#[cfg(test)]
#[path = "tool-call-tests.rs"]
mod tests;
