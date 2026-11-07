use std::collections::{HashMap, HashSet};

use markhor_contract::adapter::AdapterEvent;
use markhor_contract::run_end::EndReason;
use markhor_contract::usage_limits::ObservedLimits;
use serde_json::Value;

use crate::ending::{TurnEnd, turn_end};
use crate::rate_limits::updated_limits;
use crate::usage::UsageTrack;
use crate::wire::text_at;

#[path = "normalize-errors.rs"]
mod error_events;
#[path = "normalize-items.rs"]
mod item_events;
#[path = "normalize-mcp.rs"]
mod mcp;
#[path = "normalize-plan.rs"]
mod plan;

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
    /* started items not yet completed */
    open_items: HashSet<String>,
    retries: u32,
    failure: Option<(Option<EndReason>, String)>,
    limits: Option<ObservedLimits>,
    plans: u32,
    /* newest summary part seen, per reasoning item */
    summary_part: Option<(String, u64)>,
}

impl Normalizer {
    pub fn new(compacting: bool) -> Self {
        Self {
            compacting,
            ..Self::default()
        }
    }

    /* summary parts arrive with no break between them */
    fn summary_break(&mut self, params: &Value) -> &'static str {
        let item = text_at(params, "/itemId").to_owned();
        let part = params["summaryIndex"].as_u64().unwrap_or(0);

        let later = self
            .summary_part
            .as_ref()
            .is_some_and(|(seen, index)| *seen == item && part > *index);

        self.summary_part = Some((item, part));

        if later { "\n\n" } else { "" }
    }

    /* an open tool may stay silent for long */
    pub fn working(&self) -> bool {
        !self.open_items.is_empty()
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
            "item/commandExecution/outputDelta" => Normalized::events(
                delta(params)
                    .map(|delta| AdapterEvent::ToolOutput {
                        tool_id: text_at(params, "/itemId").to_owned(),
                        delta,
                        replace: false,
                    })
                    .into_iter()
                    .collect(),
            ),
            "item/reasoning/textDelta" => Normalized::events(
                delta(params)
                    .map(AdapterEvent::ReasoningDelta)
                    .into_iter()
                    .collect(),
            ),
            "item/reasoning/summaryTextDelta" => Normalized::events(
                delta(params)
                    .map(|text| format!("{}{text}", self.summary_break(params)))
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
            "account/rateLimits/updated" => {
                self.limits = updated_limits(params);

                Normalized::events(
                    self.limits
                        .clone()
                        .map(AdapterEvent::LimitsObserved)
                        .into_iter()
                        .collect(),
                )
            }
            "mcpServer/startupStatus/updated" => Normalized::events(mcp::mcp_event(params)),
            "error" => Normalized::events(self.error_notice(params)),
            "turn/plan/updated" => {
                self.plans += 1;

                Normalized::events(plan::plan_events(params, self.plans))
            }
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
                end: Some(self.classified(
                    turn_end(
                        text_at(params, "/turn/status"),
                        text_at(params, "/turn/error/message"),
                        interrupted,
                    ),
                    params,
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
