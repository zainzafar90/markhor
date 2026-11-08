use markhor_contract::adapter::AdapterEvent;
use serde_json::Value;

use crate::normalize::Normalizer;
use crate::wire::text_at;

impl Normalizer {
    pub(crate) fn tool_started(&mut self, body: &Value) -> Vec<AdapterEvent> {
        let id = text_at(body, "/toolCallId");

        if id.is_empty() || !self.called.insert(id.to_owned()) {
            return Vec::new();
        }

        self.open_tools.insert(id.to_owned());

        vec![AdapterEvent::ToolCall {
            tool_id: id.to_owned(),
            name: text_at(body, "/toolName").to_owned(),
            input: body.get("args").unwrap_or(&Value::Null).to_string(),
        }]
    }

    pub(crate) fn tool_ended(&mut self, body: &Value) -> Vec<AdapterEvent> {
        if text_at(body, "/toolCallId").is_empty() {
            return Vec::new();
        }

        let mut events = self.tool_started(body);

        self.open_tools.remove(text_at(body, "/toolCallId"));

        events.push(AdapterEvent::ToolResult {
            tool_id: text_at(body, "/toolCallId").to_owned(),
            is_error: body["isError"] == true,
            output: content_text(body, "/result/content"),
        });

        events
    }

    /* pi sends full output each time */
    pub(crate) fn tool_progress(&self, body: &Value) -> Vec<AdapterEvent> {
        let id = text_at(body, "/toolCallId");
        let snapshot = content_text(body, "/partialResult/content");

        if !self.open_tools.contains(id) || snapshot.is_empty() {
            return Vec::new();
        }

        vec![AdapterEvent::ToolOutput {
            tool_id: id.to_owned(),
            delta: snapshot,
            replace: true,
        }]
    }
}

fn content_text(body: &Value, at: &str) -> String {
    body.pointer(at)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|block| block.get("text").and_then(Value::as_str))
        .collect::<Vec<_>>()
        .join("\n")
}
