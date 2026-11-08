use markhor_contract::adapter::{AdapterError, TurnImage, TurnRequest};
use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind};
use serde_json::{Value, json};

use crate::session::LiveThread;
use crate::turn_policy::{apply_controls, collaboration_mode};
use crate::wire::{TURN_ID, request_line};

pub const COMPACT_METHOD: &str = "thread/compact/start";

fn compact_line(thread_id: &str) -> String {
    request_line(TURN_ID, COMPACT_METHOD, json!({ "threadId": thread_id }))
}

pub const REVIEW_COMMAND: &str = "/review";
pub const REVIEW_METHOD: &str = "review/start";

/* only a bare /review; arguments stay a prompt */
pub fn reviews(request: &TurnRequest) -> bool {
    request.text.trim() == REVIEW_COMMAND
}

pub fn review_command() -> AgentCommand {
    AgentCommand {
        name: REVIEW_COMMAND.trim_start_matches('/').to_owned(),
        description: Some("Review the uncommitted changes".to_owned()),
        kind: AgentCommandKind::Command,
    }
}

pub fn command_line(request: &TurnRequest, thread_id: &str) -> Option<String> {
    if request.compacts() {
        return Some(compact_line(thread_id));
    }

    reviews(request).then(|| review_line(thread_id))
}

fn review_line(thread_id: &str) -> String {
    let params = json!({
        "threadId": thread_id,
        "target": { "type": "uncommittedChanges" },
        "delivery": "inline",
    });

    request_line(TURN_ID, REVIEW_METHOD, params)
}

pub fn text_input(text: &str) -> Value {
    json!({ "type": "text", "text": text, "text_elements": [] })
}

/* fail the start, never drop an image */
pub fn check_images(images: &[TurnImage]) -> Result<(), AdapterError> {
    for image in images {
        if let Err(error) = std::fs::File::open(&image.path) {
            return Err(AdapterError::InvalidRequest(unreadable(image, &error)));
        }
    }

    Ok(())
}

fn unreadable(image: &TurnImage, error: &std::io::Error) -> String {
    format!("image \"{}\" is unreadable: {error}", image.name)
}

/* text first, then one data URL per image */
fn turn_input(request: &TurnRequest) -> Result<Vec<Value>, String> {
    let mut input = vec![text_input(&request.text)];

    for image in &request.images {
        let url = image
            .data_url()
            .map_err(|error| unreadable(image, &error))?;

        input.push(json!({ "type": "image", "url": url }));
    }

    Ok(input)
}

/* default_effort replaces one the thread kept */
pub fn turn_line(
    thread: &LiveThread,
    request: &TurnRequest,
    model: Option<&str>,
    default_effort: Option<&str>,
) -> Result<String, String> {
    let mut params = json!({
        "threadId": thread.id,
        "input": turn_input(request)?,
        "cwd": request.cwd,
        "clientUserMessageId": request.run_id.to_string(),
        /* without it many models think silently */
        "summary": "auto",
    });

    if let Some(model) = model {
        params["model"] = Value::String(model.to_owned());
    }

    if let Some(effort) = default_effort {
        params["effort"] = Value::String(effort.to_owned());
    }

    apply_controls(&mut params, &request.controls);

    let mode = collaboration_mode(
        &request.controls,
        thread.experimental,
        &thread.reported_model,
        default_effort,
    );

    if let Some(mode) = mode {
        params["collaborationMode"] = mode;
    }

    Ok(request_line(TURN_ID, "turn/start", params))
}
