use std::collections::HashMap;

use markhor_contract::adapter::AdapterEvent;
use markhor_contract::context_window::ContextFill;
use serde_json::{Value, json};

use crate::acp_commands::parse_commands;
use crate::acp_tool::content_block_text;
use crate::acp_update_tool::{Tool, tool_events};

/* the to-do panel reads this tool name */
const PLAN_TOOL: &str = "TodoWrite";

#[derive(Debug, Default)]
pub struct UpdateState {
    pub(crate) tools: HashMap<String, Tool>,
    plans: u32,
    pub(crate) retained_bytes: usize,
}

#[derive(Debug, PartialEq)]
pub enum Mapped {
    Events(Vec<AdapterEvent>),
    Ignored(String),
    Exhausted,
}

pub fn map_update(update: &Value, state: &mut UpdateState) -> Mapped {
    let kind = update
        .get("sessionUpdate")
        .and_then(Value::as_str)
        .unwrap_or("");

    match kind {
        "agent_message_chunk" => chunk(update, kind, AdapterEvent::TextDelta),
        "agent_thought_chunk" => chunk(update, kind, AdapterEvent::ReasoningDelta),
        "tool_call" | "tool_call_update" => tool_events(update, state),
        "plan" => plan_events(update, state),
        "usage_update" => usage_event(update),
        "available_commands_update" => Mapped::Events(vec![AdapterEvent::Commands(
            parse_commands(update.get("availableCommands")),
        )]),
        other => Mapped::Ignored(other.to_owned()),
    }
}

fn chunk(update: &Value, kind: &str, wrap: fn(String) -> AdapterEvent) -> Mapped {
    let text = update
        .get("content")
        .and_then(content_block_text)
        .filter(|text| !text.is_empty());

    match text {
        Some(text) => Mapped::Events(vec![wrap(text.to_owned())]),
        None => Mapped::Ignored(format!("{kind}:non-text")),
    }
}

fn plan_events(update: &Value, state: &mut UpdateState) -> Mapped {
    let Some(entries) = update.get("entries").and_then(Value::as_array) else {
        return Mapped::Ignored("plan:no-entries".to_owned());
    };
    let todos: Vec<Value> = entries
        .iter()
        .map(|entry| {
            json!({
                "content": entry.get("content").and_then(Value::as_str).unwrap_or(""),
                "status": entry.get("status").and_then(Value::as_str).unwrap_or("pending"),
            })
        })
        .collect();

    state.plans += 1;

    let tool_id = format!("plan:{}", state.plans);

    Mapped::Events(vec![
        AdapterEvent::ToolCall {
            tool_id: tool_id.clone(),
            name: PLAN_TOOL.to_owned(),
            input: json!({ "todos": todos }).to_string(),
        },
        AdapterEvent::ToolResult {
            tool_id,
            is_error: false,
            output: String::new(),
        },
    ])
}

fn usage_event(update: &Value) -> Mapped {
    let used = update.get("used").and_then(Value::as_u64);
    let window = update
        .get("size")
        .and_then(Value::as_u64)
        .filter(|size| *size > 0);

    match used {
        Some(used_tokens) => Mapped::Events(vec![AdapterEvent::Context(ContextFill {
            used_tokens,
            window_tokens: window,
        })]),
        None => Mapped::Ignored("usage_update:no-used".to_owned()),
    }
}

#[cfg(test)]
#[path = "acp-update-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "acp-update-output-tests.rs"]
mod output_tests;

#[cfg(test)]
#[path = "acp-update-budget-tests.rs"]
mod budget_tests;
