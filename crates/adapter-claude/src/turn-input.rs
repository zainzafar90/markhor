use markhor_contract::adapter::{AdapterError, TurnRequest};
use markhor_contract::turn_input::{IMAGE_MIMES, SteerInput, TurnImage};
use serde_json::{Value, json};
use tokio::sync::mpsc;

use crate::launch::validate_request;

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
) -> Result<(TurnInput, mpsc::Sender<SteerInput>), AdapterError> {
    validate_request(&request)?;

    let content = prompt_content(&request)?;
    let (sender, steers) = mpsc::channel(STEER_BUFFER);
    let input = TurnInput {
        request,
        content,
        steers,
    };

    Ok((input, sender))
}

/* image blocks first, then one text block */
pub fn prompt_content(request: &TurnRequest) -> Result<Value, AdapterError> {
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

    if blocks.is_empty() {
        return Ok(Value::String(text));
    }

    blocks.push(json!({ "type": "text", "text": text }));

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
