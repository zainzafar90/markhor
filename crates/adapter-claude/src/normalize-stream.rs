use markhor_contract::adapter::AdapterEvent;

use super::Normalizer;
use crate::wire::StreamEventFrame;

impl Normalizer {
    pub(super) fn stream_event(&mut self, stream: StreamEventFrame) -> Vec<AdapterEvent> {
        if stream.parent_tool_use_id.is_some() {
            return Vec::new();
        }

        let event = stream.event;

        if event.kind == "message_start" {
            if let Some(id) = event.message.id {
                self.streamed_messages.insert(id);
            }

            return Vec::new();
        }

        if event.kind != "content_block_delta" {
            return Vec::new();
        }

        match event.delta.kind.as_str() {
            "text_delta" if !event.delta.text.is_empty() => {
                vec![AdapterEvent::TextDelta(event.delta.text)]
            }
            "thinking_delta" if !event.delta.thinking.is_empty() => {
                vec![AdapterEvent::ReasoningDelta(event.delta.thinking)]
            }
            _ => Vec::new(),
        }
    }
}
