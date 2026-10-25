use std::collections::{HashMap, HashSet};

use serde_json::Value;
use zenro_contract::adapter::AdapterEvent;

use crate::ending::{TurnEnd, turn_end};
use crate::rate_limits::updated_limits;
use crate::usage::UsageTrack;
use crate::wire::text_at;

#[path = "normalize-items.rs"]
mod item_events;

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
    compacting: bool,
}

impl Normalizer {
    pub fn new(compacting: bool) -> Self {
        Self {
            compacting,
            ..Self::default()
        }
    }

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
                events: [
                    self.usage.finish().map(AdapterEvent::Usage),
                    self.usage
                        .context(self.compacting)
                        .map(AdapterEvent::Context),
                ]
                .into_iter()
                .flatten()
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
}

fn delta(params: &Value) -> Option<String> {
    let text = text_at(params, "/delta");

    (!text.is_empty()).then(|| text.to_owned())
}
