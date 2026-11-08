use std::path::Path;

use markhor_contract::adapter::{AdapterError, TurnRequest};
use markhor_contract::turn_input::{IMAGE_MIMES, SteerInput, TurnImage};
use serde_json::{Value, json};
use tokio::sync::mpsc;

use crate::launch::validate_request;
use crate::skill_dispatch::{find_skill_split, skill_on_disk, skill_roots};

/* Claude's API refuses larger inline images */
const INLINE_IMAGE_CAP: u64 = 5 * 1024 * 1024;

pub struct TurnInput {
    pub request: TurnRequest,
    /* the first prompt's message content */
    pub content: Value,
    pub steers: mpsc::Receiver<SteerInput>,
}

/* steers queue here until the turn reads them */
const STEER_BUFFER: usize = 16;

/* the checked request, its prompt, its steer inbox */
pub fn turn_input(
    request: TurnRequest,
    config_root: Option<&Path>,
) -> Result<(TurnInput, mpsc::Sender<SteerInput>), AdapterError> {
    validate_request(&request)?;

    let content = prompt_content(&request, config_root)?;
    let (sender, steers) = mpsc::channel(STEER_BUFFER);
    let input = TurnInput {
        request,
        content,
        steers,
    };

    Ok((input, sender))
}

/* image blocks first, then the text blocks */
pub fn prompt_content(
    request: &TurnRequest,
    config_root: Option<&Path>,
) -> Result<Value, AdapterError> {
    let mut text = request.text.clone();
    let mut blocks = Vec::new();

    for image in &request.images {
        match image_block(image)? {
            Some(block) => blocks.push(block),
            None => {
                text.push_str("\n\n");
                text.push_str(&image.path_note());
            }
        }
    }

    let roots = skill_roots(
        &request.cwd,
        request.spawn.config_dir.as_deref().or(config_root),
    );
    let split = find_skill_split(&text, |name| skill_on_disk(&roots, name));

    if blocks.is_empty() && split.is_none() {
        return Ok(Value::String(text));
    }

    match split {
        Some(split) => {
            blocks.push(json!({ "type": "text", "text": split.leading }));
            blocks.push(json!({ "type": "text", "text": split.command }));
        }
        None => blocks.push(json!({ "type": "text", "text": text })),
    }

    Ok(Value::Array(blocks))
}

/* None: over the inline cap */
fn image_block(image: &TurnImage) -> Result<Option<Value>, AdapterError> {
    let invalid =
        |reason: String| AdapterError::InvalidRequest(format!("image \"{}\" {reason}", image.name));

    if !IMAGE_MIMES.contains(&image.mime.as_str()) {
        return Err(invalid(format!("has unsupported type {}", image.mime)));
    }

    let unreadable = |error: std::io::Error| invalid(format!("could not be read: {error}"));
    let size = image.size().map_err(unreadable)?;

    if size > INLINE_IMAGE_CAP {
        tracing::warn!(image = %image.name, size, "image over Claude's inline cap; sent as a path");

        return Ok(None);
    }

    let data = image.base64().map_err(unreadable)?;

    Ok(Some(json!({
        "type": "image",
        "source": { "type": "base64", "media_type": image.mime, "data": data },
    })))
}
