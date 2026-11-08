use markhor_contract::adapter::AdapterEvent;
use serde_json::{Map, Value};

use crate::items_collab::{AGENT, collab_item};
use crate::wire::text_at;

pub struct ToolItem {
    pub id: String,
    pub name: String,
    pub item: Value,
}

pub fn tool_item(item: &Value) -> Option<ToolItem> {
    if let Some(agent) = collab_item(item) {
        return Some(agent);
    }

    let name = text_at(item, "/type");
    let id = text_at(item, "/id");

    if id.is_empty() || input_keys(name).is_empty() {
        return None;
    }

    Some(ToolItem {
        id: id.to_owned(),
        name: name.to_owned(),
        item: item.clone(),
    })
}

fn input_keys(kind: &str) -> &'static [&'static str] {
    match kind {
        "commandExecution" => &["command", "cwd"],
        "fileChange" => &["changes"],
        "permissions" => &["permissions", "cwd"],
        "mcpToolCall" => &["server", "tool", "arguments"],
        "webSearch" => &["query"],
        "requestUserInput" => &["questions"],
        "mcpServerElicitation" => &["serverName", "message"],
        AGENT => &["description", "tool", "prompt", "model"],
        _ => &[],
    }
}

impl ToolItem {
    pub fn call(&self) -> AdapterEvent {
        let mut input = Map::new();

        for key in input_keys(&self.name) {
            if let Some(value) = self.item.get(*key).filter(|value| !value.is_null()) {
                input.insert((*key).to_owned(), compact(key, value));
            }
        }

        AdapterEvent::ToolCall {
            tool_id: self.id.clone(),
            name: self.name.clone(),
            input: Value::Object(input).to_string(),
        }
    }

    /* the item's own exitCode, if any */
    pub fn exit(&self) -> Option<AdapterEvent> {
        let code = self.item.get("exitCode")?.as_i64()?;

        Some(AdapterEvent::ToolExit {
            tool_id: self.id.clone(),
            code: i32::try_from(code).ok()?,
        })
    }

    pub fn result(&self) -> AdapterEvent {
        AdapterEvent::ToolResult {
            tool_id: self.id.clone(),
            is_error: failed(&self.item),
            output: output(&self.item),
        }
    }
}

/* diffs stay out of tool input */
fn compact(key: &str, value: &Value) -> Value {
    let Some(changes) = value.as_array().filter(|_| key == "changes") else {
        return value.clone();
    };

    let paths = changes
        .iter()
        .map(|change| {
            let mut kept = Map::new();

            for field in ["path", "kind"] {
                if let Some(value) = change.get(field) {
                    kept.insert(field.to_owned(), value.clone());
                }
            }

            Value::Object(kept)
        })
        .collect();

    Value::Array(paths)
}

fn failed(item: &Value) -> bool {
    let status = text_at(item, "/status");
    let exit_code = item.get("exitCode").and_then(Value::as_i64);
    let error = item.get("error").is_some_and(|error| !error.is_null());

    matches!(status, "failed" | "declined") || exit_code.is_some_and(|code| code != 0) || error
}

fn output(item: &Value) -> String {
    if let Some(text) = item.get("aggregatedOutput").and_then(Value::as_str) {
        return text.to_owned();
    }

    let error = text_at(item, "/error/message");

    if !error.is_empty() {
        return error.to_owned();
    }

    let Some(content) = item.pointer("/result/content").and_then(Value::as_array) else {
        return String::new();
    };

    content
        .iter()
        .filter_map(|part| part.get("text").and_then(Value::as_str))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn file_changes_drop_their_diffs() {
        let item = json!({
            "type": "fileChange", "id": "f1", "status": "completed",
            "changes": [{ "path": "/w/a.rs", "kind": "add", "diff": "+big" }],
        });

        let tool = tool_item(&item).unwrap();

        assert_eq!(
            tool.call(),
            AdapterEvent::ToolCall {
                tool_id: "f1".into(),
                name: "fileChange".into(),
                input: r#"{"changes":[{"kind":"add","path":"/w/a.rs"}]}"#.into(),
            }
        );
    }

    #[test]
    fn nonzero_exit_is_an_error_with_its_output() {
        let item = json!({
            "type": "commandExecution", "id": "c1", "command": "false",
            "status": "completed", "exitCode": 1, "aggregatedOutput": "nope",
        });

        assert_eq!(
            tool_item(&item).unwrap().result(),
            AdapterEvent::ToolResult {
                tool_id: "c1".into(),
                is_error: true,
                output: "nope".into(),
            }
        );
    }

    #[test]
    fn a_command_item_reports_its_exit_code_only_when_it_has_one() {
        let done = json!({ "type": "commandExecution", "id": "c1", "exitCode": -9 });
        let running = json!({ "type": "commandExecution", "id": "c2", "exitCode": null });
        let huge = json!({ "type": "commandExecution", "id": "c3", "exitCode": 1_i64 << 40 });

        assert_eq!(
            tool_item(&done).unwrap().exit(),
            Some(AdapterEvent::ToolExit {
                tool_id: "c1".into(),
                code: -9,
            })
        );
        assert_eq!(tool_item(&running).unwrap().exit(), None);
        assert_eq!(tool_item(&huge).unwrap().exit(), None);
    }

    #[test]
    fn non_tool_items_are_skipped() {
        assert!(tool_item(&json!({ "type": "agentMessage", "id": "m1" })).is_none());
        assert!(tool_item(&json!({ "type": "reasoning", "id": "r1" })).is_none());
    }
}
