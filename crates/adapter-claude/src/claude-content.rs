use markhor_contract::adapter::AdapterEvent;
use serde_json::Value;

use crate::wire::{ContentBlock, MessageFrame};

/* streamed messages already sent their text */
pub fn assistant_block(block: ContentBlock, streamed: bool) -> Option<AdapterEvent> {
    match block.kind.as_str() {
        "tool_use" => Some(AdapterEvent::ToolCall {
            tool_id: block.id,
            name: block.name,
            input: block.input.to_string(),
        }),
        "text" if !streamed && !block.text.is_empty() => Some(AdapterEvent::TextDelta(block.text)),
        "thinking" if !streamed && !block.thinking.is_empty() => {
            Some(AdapterEvent::ReasoningDelta(block.thinking))
        }
        _ => None,
    }
}

pub fn tool_results(message: MessageFrame) -> Vec<AdapterEvent> {
    if message.parent_tool_use_id.is_some() {
        return Vec::new();
    }

    message
        .message
        .blocks()
        .into_iter()
        .filter(|block| block.kind == "tool_result")
        .map(|block| AdapterEvent::ToolResult {
            output: tool_output(&block.content),
            tool_id: block.tool_use_id,
            is_error: block.is_error.unwrap_or(false),
        })
        .collect()
}

pub fn tool_output(content: &Value) -> String {
    match content {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        Value::Array(items) => items
            .iter()
            .filter_map(|item| item.get("text").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
        other => other.to_string(),
    }
}
