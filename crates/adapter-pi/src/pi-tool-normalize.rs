use markhor_contract::adapter::AdapterEvent;
use markhor_contract::tool_image::{MAX_TOOL_IMAGES, ToolImage};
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

        let images = result_images(body);

        if !images.is_empty() {
            events.push(AdapterEvent::ToolImages {
                tool_id: text_at(body, "/toolCallId").to_owned(),
                images,
            });
        }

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

/* bad parts are dropped; the text stays */
fn result_images(body: &Value) -> Vec<ToolImage> {
    body.pointer("/result/content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|block| block.get("type").and_then(Value::as_str) == Some("image"))
        .filter_map(|block| {
            ToolImage::from_base64(
                block.get("mimeType")?.as_str()?,
                block.get("data")?.as_str()?,
            )
        })
        .take(MAX_TOOL_IMAGES)
        .collect()
}

#[cfg(test)]
mod image_tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_result_image_is_sent_before_its_result() {
        let mut normalizer = Normalizer::default();
        let body = json!({
            "toolCallId": "t1",
            "toolName": "read",
            "result": { "content": [
                { "type": "text", "text": "ok" },
                { "type": "image", "data": "aGk=", "mimeType": "image/png" },
                { "type": "image", "data": "!!", "mimeType": "image/png" },
            ] },
        });
        let events = normalizer.tool_ended(&body);

        assert!(matches!(&events[1], AdapterEvent::ToolImages { images, .. } if images.len() == 1));
        assert!(matches!(&events[2], AdapterEvent::ToolResult { output, .. } if output == "ok"));
    }
}
