use markhor_contract::context_window::CompactTrigger;
use serde::Deserialize;
use serde_json::Value;

use crate::bus::{Asked, BusEvent, Frame, Kind, Native};
use crate::failure::Failure;
use crate::payload::{content_text, error_text, tokens};

#[derive(Debug, Default, Deserialize)]
struct Data {
    #[serde(rename = "sessionID", default)]
    session: String,
    #[serde(rename = "assistantMessageID", default)]
    message: String,
    #[serde(rename = "parentID", default)]
    parent: Option<String>,
    #[serde(rename = "requestID", default)]
    request: String,
    #[serde(rename = "inboxID", default)]
    inbox: String,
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
    cost: Option<Value>,
    #[serde(default)]
    source: Value,
    #[serde(default)]
    resources: Vec<String>,
    #[serde(default)]
    metadata: Value,
    #[serde(default)]
    title: String,
    #[serde(default)]
    attempt: u64,
    /* compaction: manual or auto */
    #[serde(default)]
    reason: String,
    #[serde(default)]
    fields: Value,
    /* form.created nests its id and session */
    #[serde(default)]
    form: Option<Box<Data>>,
}

/* provider call ids repeat across messages */
pub fn tool_id(message: &str, call: &str) -> String {
    format!("{message}:{call}")
}

/* v2 /api/event frame: {id, type, data} */
pub fn parse_frame(event: &Value) -> Option<Frame> {
    let kind = event.get("type")?.as_str()?;
    let mut data = Data::deserialize(event.get("data")?).ok()?;

    if let Some(form) = data.form.take() {
        data = *form;
    }

    if data.session.is_empty() {
        return None;
    }

    let frame_id = event.get("id").and_then(Value::as_str).unwrap_or_default();
    let event = bus_event(kind, frame_id, &data);

    Some(Frame {
        session: data.session,
        event,
    })
}

fn bus_event(kind: &str, frame_id: &str, data: &Data) -> BusEvent {
    let tool = || tool_id(&data.message, &data.id);
    let counted = || tokens(&data.tokens, data.cost.as_ref());

    let delta = |kind| BusEvent::Delta {
        message: data.message.clone(),
        kind,
        text: data.delta.clone(),
    };

    match kind {
        "session.execution.started" => BusEvent::ExecutionStarted,
        "session.execution.succeeded" => BusEvent::ExecutionEnded(Native::Succeeded),
        "session.execution.failed" => {
            BusEvent::ExecutionEnded(Native::Failed(Failure::of(&data.error)))
        }
        "session.execution.interrupted" => BusEvent::ExecutionEnded(Native::Interrupted),
        "session.step.ended" | "session.step.failed" => match counted() {
            Some(tokens) => BusEvent::StepEnded {
                message: data.message.clone(),
                tokens,
            },
            None => BusEvent::Ignored,
        },
        "session.compaction.started" => {
            BusEvent::CompactionStarted(CompactTrigger::of_command(data.reason == "manual"))
        }
        "session.compaction.ended" => BusEvent::Compacted,
        "session.compaction.failed" => BusEvent::CompactionFailed(Failure::of(&data.error)),
        "session.retry.scheduled" => BusEvent::Retry {
            attempt: data.attempt,
            failure: Failure::of(&data.error),
        },
        "session.usage.updated" => counted().map_or(BusEvent::Ignored, BusEvent::SessionTotal),
        "session.usage.recorded" if !frame_id.is_empty() => match counted() {
            Some(tokens) => BusEvent::SideUsage {
                id: frame_id.to_owned(),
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
        "session.tool.progress" => match data.metadata.get("shellID").and_then(Value::as_str) {
            Some(shell) => BusEvent::ToolShell {
                tool: tool(),
                shell: shell.to_owned(),
            },
            None => BusEvent::Ignored,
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
        "permission.asked" if !data.id.is_empty() => BusEvent::Permission(Asked {
            id: data.id.clone(),
            action: data.action.clone(),
            tool: source_tool(&data.source),
            resources: data.resources.clone(),
            metadata: data.metadata.clone(),
        }),
        "permission.replied" if !data.request.is_empty() => BusEvent::PermissionSettled {
            id: data.request.clone(),
        },
        "question.asked" if !data.id.is_empty() => BusEvent::Question {
            id: data.id.clone(),
        },
        "form.created" if !data.id.is_empty() => BusEvent::Form {
            id: data.id.clone(),
            title: data.title.clone(),
            fields: data.fields.clone(),
        },
        "session.inbox.delivered" if !data.inbox.is_empty() => {
            BusEvent::InboxDelivered(data.inbox.clone())
        }
        "session.inbox.cancelled" if !data.inbox.is_empty() => {
            BusEvent::InboxCancelled(data.inbox.clone())
        }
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
#[path = "wire-tests.rs"]
mod tests;
