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
    let text = request.text.clone();
    let mut blocks = Vec::new();

    for image in &request.images {
        blocks.push(image_block(image)?);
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

fn invalid(image: &TurnImage, reason: String) -> AdapterError {
    AdapterError::InvalidRequest(format!("image \"{}\" {reason}", image.name))
}

/* the checked request, before any warm agent is taken */
pub fn validate_turn(request: &TurnRequest) -> Result<(), AdapterError> {
    validate_request(request)?;

    request.images.iter().try_for_each(check_image)
}

fn check_image(image: &TurnImage) -> Result<(), AdapterError> {
    if !IMAGE_MIMES.contains(&image.mime.as_str()) {
        return Err(invalid(
            image,
            format!("has unsupported type {}", image.mime),
        ));
    }

    let size = image
        .size()
        .map_err(|error| invalid(image, format!("could not be read: {error}")))?;

    match size > INLINE_IMAGE_CAP {
        true => Err(invalid(
            image,
            "is over 5 MiB, which Claude cannot take inline; resize it or choose Send as saved paths"
                .to_owned(),
        )),
        false => Ok(()),
    }
}

fn image_block(image: &TurnImage) -> Result<Value, AdapterError> {
    check_image(image)?;

    let data = image
        .base64()
        .map_err(|error| invalid(image, format!("could not be read: {error}")))?;

    Ok(json!({
        "type": "image",
        "source": { "type": "base64", "media_type": image.mime, "data": data },
    }))
}
