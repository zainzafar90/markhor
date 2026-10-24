use serde::Deserialize;
use serde_json::Value;

use crate::payload::{Tokens, content_text, error_text, tokens};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    Text,
    Reasoning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Native {
    Succeeded,
    Failed(Option<String>),
    Interrupted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BusEvent {
    ExecutionStarted,
    ExecutionEnded(Native),
    StepEnded {
        message: String,
        tokens: Tokens,
    },
    Delta {
        message: String,
        kind: Kind,
        text: String,
    },
    ToolNamed {
        tool: String,
        name: String,
    },
    ToolCalled {
        tool: String,
        input: String,
    },
    ToolDone {
        tool: String,
        is_error: bool,
        output: String,
    },
    Permission {
        id: String,
        action: String,
        tool: Option<String>,
    },
    ChildCreated {
        parent: String,
    },
    Ignored,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub session: String,
    pub event: BusEvent,
}

#[derive(Debug, Default, Deserialize)]
struct Data {
    #[serde(rename = "sessionID", default)]
    session: String,
    #[serde(rename = "assistantMessageID", default)]
    message: String,
    #[serde(rename = "parentID", default)]
    parent: Option<String>,
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    delta: String,
    #[serde(default)]
    action: String,
    #[serde(default)]
    input: Value,
    #[serde(default)]
    content: Value,
    #[serde(default)]
    error: Value,
    #[serde(default)]
    tokens: Value,
    #[serde(default)]
    source: Value,
}

/* provider call ids repeat across messages */
pub fn tool_id(message: &str, call: &str) -> String {
    format!("{message}:{call}")
}

/* v2 /api/event frame: {id, type, data} */
pub fn parse_frame(event: &Value) -> Option<Frame> {
    let kind = event.get("type")?.as_str()?;
    let data = Data::deserialize(event.get("data")?).ok()?;

    if data.session.is_empty() {
        return None;
    }

    let event = bus_event(kind, &data);

    Some(Frame {
        session: data.session,
        event,
    })
}

fn bus_event(kind: &str, data: &Data) -> BusEvent {
    let tool = || tool_id(&data.message, &data.id);
    let delta = |kind| BusEvent::Delta {
        message: data.message.clone(),
        kind,
        text: data.delta.clone(),
    };

    match kind {
        "session.execution.started" => BusEvent::ExecutionStarted,
        "session.execution.succeeded" => BusEvent::ExecutionEnded(Native::Succeeded),
        "session.execution.failed" => {
            BusEvent::ExecutionEnded(Native::Failed(error_text(&data.error)))
        }
        "session.execution.interrupted" => BusEvent::ExecutionEnded(Native::Interrupted),
        "session.step.ended" => match tokens(&data.tokens) {
            Some(tokens) => BusEvent::StepEnded {
                message: data.message.clone(),
                tokens,
            },
            None => BusEvent::Ignored,
        },
        "session.text.delta" => delta(Kind::Text),
        "session.reasoning.delta" => delta(Kind::Reasoning),
        "session.tool.input.started" => BusEvent::ToolNamed {
            tool: tool(),
            name: data.name.clone(),
        },
        "session.tool.called" => BusEvent::ToolCalled {
            tool: tool(),
            input: data.input.to_string(),
        },
        "session.tool.success" => BusEvent::ToolDone {
            tool: tool(),
            is_error: false,
            output: content_text(&data.content),
        },
        "session.tool.failed" | "session.tool.error" => BusEvent::ToolDone {
            tool: tool(),
            is_error: true,
            output: error_text(&data.error).unwrap_or_default(),
        },
        "permission.asked" if !data.id.is_empty() => BusEvent::Permission {
            id: data.id.clone(),
            action: data.action.clone(),
            tool: source_tool(&data.source),
        },
        "session.created" => match &data.parent {
            Some(parent) => BusEvent::ChildCreated {
                parent: parent.clone(),
            },
            None => BusEvent::Ignored,
        },
        _ => BusEvent::Ignored,
    }
}

/* Permission.Source names the waiting tool call */
fn source_tool(source: &Value) -> Option<String> {
    let message = source.get("messageID")?.as_str()?;
    let call = source.get("id")?.as_str()?;

    Some(tool_id(message, call))
}

#[cfg(test)]
#[path = "wire_tests.rs"]
mod tests;
