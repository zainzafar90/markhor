use std::collections::HashMap;

use serde_json::{Value, json};
use zenro_contract::adapter::AdapterEvent;
use zenro_contract::context_window::ContextFill;

use crate::acp_tool::{content_block_text, tool_name_and_input, tool_output};

/* the transcript's to-do panel reads this tool name */
const PLAN_TOOL: &str = "TodoWrite";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Open,
    Done,
}

/* tool calls seen this turn, and how many plans */
#[derive(Debug, Default)]
pub struct UpdateState {
    tools: HashMap<String, Phase>,
    plans: u32,
}

/* ignored carries the update kind, never its content */
#[derive(Debug, PartialEq)]
pub enum Mapped {
    Events(Vec<AdapterEvent>),
    Ignored(String),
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

fn tool_events(update: &Value, state: &mut UpdateState) -> Mapped {
    let id = update
        .get("toolCallId")
        .and_then(Value::as_str)
        .unwrap_or("");

    if id.is_empty() {
        return Mapped::Ignored("tool_call:no-id".to_owned());
    }

    let mut events = Vec::new();

    if !state.tools.contains_key(id) {
        let (name, input) = tool_name_and_input(update);

        state.tools.insert(id.to_owned(), Phase::Open);
        events.push(AdapterEvent::ToolCall {
            tool_id: id.to_owned(),
            name,
            input,
        });
    }

    let failed = match update.get("status").and_then(Value::as_str) {
        Some("completed") => Some(false),
        Some("failed") => Some(true),
        _ => None,
    };

    if let Some(is_error) = failed
        && state.tools.insert(id.to_owned(), Phase::Done) == Some(Phase::Open)
    {
        events.push(AdapterEvent::ToolResult {
            tool_id: id.to_owned(),
            is_error,
            output: tool_output(update),
        });
    }

    match events.is_empty() {
        true => Mapped::Ignored("tool_call_update:repeat".to_owned()),
        false => Mapped::Events(events),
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
