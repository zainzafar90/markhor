use std::collections::{HashMap, HashSet};

use serde_json::Value;
use zenro_contract::adapter::AdapterEvent;

use crate::ending::{TurnEnd, turn_end};
use crate::items::{ToolItem, tool_item};
use crate::rate_limits::updated_limits;
use crate::usage::UsageTrack;
use crate::wire::text_at;

#[derive(Debug, Default)]
pub struct Normalized {
    pub events: Vec<AdapterEvent>,
    pub turn: Option<String>,
    pub end: Option<TurnEnd>,
}

impl Normalized {
    fn events(events: Vec<AdapterEvent>) -> Self {
        Self {
            events,
            ..Self::default()
        }
    }
}

#[derive(Default)]
pub struct Normalizer {
    called: HashSet<String>,
    streamed: HashSet<String>,
    declined: HashSet<String>,
    file_changes: HashMap<String, Value>,
    usage: UsageTrack,
}

impl Normalizer {
    pub fn notification(
        &mut self,
        method: &str,
        params: &Value,
        thread: Option<&str>,
        interrupted: bool,
    ) -> Normalized {
        let from = text_at(params, "/threadId");

        if thread.is_some_and(|ours| !from.is_empty() && from != ours) {
            self.usage.saw_child();
            tracing::debug!(
                method,
                from,
                "ignored codex notification for another thread"
            );

            return Normalized::default();
        }

        match method {
            "item/agentMessage/delta" => {
                self.streamed.insert(text_at(params, "/itemId").to_owned());

                Normalized::events(
                    delta(params)
                        .map(AdapterEvent::TextDelta)
                        .into_iter()
                        .collect(),
                )
            }
            "item/reasoning/textDelta" | "item/reasoning/summaryTextDelta" => Normalized::events(
                delta(params)
                    .map(AdapterEvent::ReasoningDelta)
                    .into_iter()
                    .collect(),
            ),
            "item/started" => Normalized::events(self.item_started(&params["item"])),
            "item/completed" => Normalized::events(self.item_completed(&params["item"])),
            "thread/tokenUsage/updated" => {
                self.usage.update(params);

                Normalized::default()
            }
            "account/rateLimits/updated" => Normalized::events(
                updated_limits(params)
                    .map(AdapterEvent::LimitsObserved)
                    .into_iter()
                    .collect(),
            ),
            "turn/started" => Normalized {
                turn: Some(text_at(params, "/turn/id").to_owned()),
                ..Normalized::default()
            },
            "turn/completed" => Normalized {
                events: self
                    .usage
                    .finish()
                    .map(AdapterEvent::Usage)
                    .into_iter()
                    .collect(),
                turn: None,
                end: Some(turn_end(
                    text_at(params, "/turn/status"),
                    text_at(params, "/turn/error/message"),
                    interrupted,
                )),
            },
            other => {
                tracing::debug!(method = other, "ignored codex notification");

                Normalized::default()
            }
        }
    }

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

    fn item_started(&mut self, item: &Value) -> Vec<AdapterEvent> {
        let Some(tool) = tool_item(item) else {
            return Vec::new();
        };

        if let Some(changes) = item.get("changes").filter(|_| tool.name == "fileChange") {
            self.file_changes.insert(tool.id.clone(), changes.clone());
        }

        self.open(&tool)
    }

    fn item_completed(&mut self, item: &Value) -> Vec<AdapterEvent> {
        if text_at(item, "/type") == "agentMessage" {
            return self.unstreamed_text(item);
        }

        let Some(tool) = tool_item(item) else {
            return Vec::new();
        };

        let mut events = self.open(&tool);

        if !self.declined.contains(&tool.id) {
            events.push(tool.result());
        }

        events
    }

    fn unstreamed_text(&self, item: &Value) -> Vec<AdapterEvent> {
        let text = text_at(item, "/text");

        if text.is_empty() || self.streamed.contains(text_at(item, "/id")) {
            return Vec::new();
        }

        vec![AdapterEvent::TextDelta(text.to_owned())]
    }
}

fn delta(params: &Value) -> Option<String> {
    let text = text_at(params, "/delta");

    (!text.is_empty()).then(|| text.to_owned())
}
