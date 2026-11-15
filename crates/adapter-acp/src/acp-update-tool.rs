use markhor_contract::adapter::AdapterEvent;
use markhor_contract::tool_image::ToolImage;
use serde_json::Value;

use crate::acp_tool::{tool_name_and_input, tool_output};
use crate::acp_tool_images::tool_images;
use crate::acp_update::{Mapped, UpdateState};
use crate::acp_update_identity::Identity;

const TOOL_LIMIT: usize = 4096;
const OUTPUT_BUDGET: usize = 32 * 1024 * 1024;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    #[default]
    Open,
    Done,
}

/* output sent before a status-only completion */
#[derive(Debug, Default)]
pub(crate) struct Tool {
    pub(crate) phase: Phase,
    pub(crate) output: String,
    images: Vec<ToolImage>,
    identity: Identity,
}

fn image_bytes(images: &[ToolImage]) -> usize {
    images.iter().map(|image| image.data.len()).sum()
}

/* a running tool's later title or input change */
fn identity_update(
    update: &Value,
    id: &str,
    state: &mut UpdateState,
) -> Result<Option<AdapterEvent>, Mapped> {
    let Some(tool) = state.tools.get_mut(id) else {
        return Ok(None);
    };

    if tool.phase != Phase::Open {
        return Ok(None);
    }

    let before = tool.identity.bytes();
    let changed = tool.identity.merge(update);
    let retained = state.retained_bytes - before + tool.identity.bytes();

    if retained > OUTPUT_BUDGET {
        return Err(Mapped::Exhausted);
    }

    state.retained_bytes = retained;

    Ok(changed.map(|(name, input)| AdapterEvent::ToolUpdate {
        tool_id: id.to_owned(),
        name,
        input,
    }))
}

pub(crate) fn tool_events(update: &Value, state: &mut UpdateState) -> Mapped {
    let id = update
        .get("toolCallId")
        .and_then(Value::as_str)
        .unwrap_or("");

    if id.is_empty() {
        return Mapped::Ignored("tool_call:no-id".to_owned());
    }

    let mut events = Vec::new();

    if !state.tools.contains_key(id) {
        if state.tools.len() >= TOOL_LIMIT {
            return Mapped::Exhausted;
        }

        if state.retained_bytes.saturating_add(id.len()) > OUTPUT_BUDGET {
            return Mapped::Exhausted;
        }

        state.retained_bytes += id.len();

        let (name, input) = tool_name_and_input(update);
        let mut tool = Tool::default();

        tool.identity.absorb(update);

        if state.retained_bytes.saturating_add(tool.identity.bytes()) > OUTPUT_BUDGET {
            return Mapped::Exhausted;
        }

        state.retained_bytes += tool.identity.bytes();
        state.tools.insert(id.to_owned(), tool);
        events.push(AdapterEvent::ToolCall {
            tool_id: id.to_owned(),
            name,
            input,
        });
    } else {
        match identity_update(update, id, state) {
            Ok(Some(event)) => events.push(event),
            Ok(None) => {}
            Err(exhausted) => return exhausted,
        }
    }

    let failed = match update.get("status").and_then(Value::as_str) {
        Some("completed") => Some(false),
        Some("failed") => Some(true),
        _ => None,
    };

    let tool = state.tools.entry(id.to_owned()).or_default();
    let output = tool_output(update);

    /* a content update replaces the earlier one */
    if tool.phase == Phase::Open && !output.is_empty() {
        let retained = state.retained_bytes - tool.output.len() + output.len();

        if retained > OUTPUT_BUDGET {
            return Mapped::Exhausted;
        }

        state.retained_bytes = retained;
        tool.output = output;

        if failed.is_none() {
            events.push(AdapterEvent::ToolOutput {
                tool_id: id.to_owned(),
                delta: tool.output.clone(),
                replace: true,
            });
        }
    }

    if tool.phase == Phase::Open {
        let images = tool_images(update);

        if !images.is_empty() {
            let held = image_bytes(&tool.images);
            let retained = state.retained_bytes - held + image_bytes(&images);

            if retained > OUTPUT_BUDGET {
                return Mapped::Exhausted;
            }

            state.retained_bytes = retained;
            tool.images = images;
        }
    }

    if let Some(is_error) = failed
        && std::mem::replace(&mut tool.phase, Phase::Done) == Phase::Open
    {
        state.retained_bytes -=
            tool.output.len() + image_bytes(&tool.images) + tool.identity.release();

        if !tool.images.is_empty() {
            events.push(AdapterEvent::ToolImages {
                tool_id: id.to_owned(),
                images: std::mem::take(&mut tool.images),
            });
        }

        events.push(AdapterEvent::ToolResult {
            tool_id: id.to_owned(),
            is_error,
            output: std::mem::take(&mut tool.output),
        });
    }

    match events.is_empty() {
        true => Mapped::Ignored("tool_call_update:repeat".to_owned()),
        false => Mapped::Events(events),
    }
}
