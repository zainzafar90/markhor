use markhor_contract::adapter::AdapterEvent;
use markhor_contract::tool_image::{MAX_TOOL_IMAGES, ToolImage};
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
        .flat_map(result_events)
        .collect()
}

/* images first, so the server pairs them */
pub fn result_events(block: ContentBlock) -> Vec<AdapterEvent> {
    let images = tool_images(&block.content);
    let mut events = Vec::with_capacity(2);

    if !images.is_empty() {
        events.push(AdapterEvent::ToolImages {
            tool_id: block.tool_use_id.clone(),
            images,
        });
    }

    events.push(AdapterEvent::ToolResult {
        output: tool_output(&block.content),
        tool_id: block.tool_use_id,
        is_error: block.is_error.unwrap_or(false),
    });

    events
}

/* bad parts are dropped; the text stays */
pub fn tool_images(content: &Value) -> Vec<ToolImage> {
    let Some(items) = content.as_array() else {
        return Vec::new();
    };

    items
        .iter()
        .filter_map(image_part)
        .take(MAX_TOOL_IMAGES)
        .collect()
}

fn image_part(item: &Value) -> Option<ToolImage> {
    if item.get("type")?.as_str()? != "image" {
        return None;
    }

    let source = item.get("source")?;

    if source.get("type")?.as_str()? != "base64" {
        return None;
    }

    ToolImage::from_base64(
        source.get("media_type")?.as_str()?,
        source.get("data")?.as_str()?,
    )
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
