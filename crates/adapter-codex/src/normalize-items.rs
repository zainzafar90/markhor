use markhor_contract::adapter::AdapterEvent;
use markhor_contract::context_window::{CompactTrigger, Compaction};
use serde_json::Value;

use super::{Normalizer, plan};
use crate::item_images::images_event;
use crate::items::{ToolItem, tool_item};
use crate::wire::text_at;

impl Normalizer {
    pub fn file_changes(&self, item_id: &str) -> Option<&Value> {
        self.file_changes.get(item_id)
    }

    pub fn declined(&mut self, tool: &ToolItem, output: &str) -> Vec<AdapterEvent> {
        self.declined.insert(tool.id.clone());

        let mut events = self.open(tool);

        events.push(AdapterEvent::ToolResult {
            tool_id: tool.id.clone(),
            is_error: true,
            output: output.to_owned(),
        });

        events
    }

    fn open(&mut self, tool: &ToolItem) -> Vec<AdapterEvent> {
        if !self.called.insert(tool.id.clone()) {
            return Vec::new();
        }

        vec![tool.call()]
    }

    pub(super) fn item_started(&mut self, item: &Value) -> Vec<AdapterEvent> {
        if !matches!(
            text_at(item, "/type"),
            "agentMessage" | "reasoning" | "userMessage"
        ) {
            self.open_items.insert(text_at(item, "/id").to_owned());
        }

        if text_at(item, "/type") == "contextCompaction" {
            let trigger = CompactTrigger::of_command(self.compacting);

            return vec![AdapterEvent::Compacting(trigger)];
        }

        let Some(tool) = tool_item(item) else {
            return Vec::new();
        };

        if let Some(changes) = item.get("changes").filter(|_| tool.name == "fileChange") {
            self.file_changes.insert(tool.id.clone(), changes.clone());
        }

        self.open(&tool)
    }

    pub(super) fn item_completed(&mut self, item: &Value) -> Vec<AdapterEvent> {
        self.open_items.remove(text_at(item, "/id"));

        if text_at(item, "/type") == "agentMessage" {
            return self.unstreamed_text(item);
        }

        if text_at(item, "/type") == "contextCompaction" {
            return self.compacted();
        }

        if text_at(item, "/type") == "exitedReviewMode" {
            return self.unstreamed_review(item);
        }

        if text_at(item, "/type") == "plan" {
            return plan::proposed_plan_events(item);
        }

        let Some(tool) = tool_item(item) else {
            return Vec::new();
        };

        let mut events = self.open(&tool);

        if !self.declined.contains(&tool.id) {
            events.extend(images_event(&tool));
            events.extend(tool.exit());
            events.push(tool.result());
        }

        events
    }

    /* Codex reports no token counts for it */
    fn compacted(&mut self) -> Vec<AdapterEvent> {
        self.usage.compacted();

        vec![AdapterEvent::Compacted(Compaction {
            before_tokens: None,
            after_tokens: None,
        })]
    }

    /* findings arrive only in the exit item */
    fn unstreamed_review(&self, item: &Value) -> Vec<AdapterEvent> {
        let text = text_at(item, "/review");

        if text.is_empty() || !self.streamed.is_empty() {
            return Vec::new();
        }

        vec![AdapterEvent::TextDelta(text.to_owned())]
    }

    fn unstreamed_text(&self, item: &Value) -> Vec<AdapterEvent> {
        let text = text_at(item, "/text");

        if text.is_empty() || self.streamed.contains(text_at(item, "/id")) {
            return Vec::new();
        }

        vec![AdapterEvent::TextDelta(text.to_owned())]
    }
}
