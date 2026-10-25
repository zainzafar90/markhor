use serde_json::{Value, json};
use tokio::sync::mpsc;
use zenro_contract::adapter::{AdapterError, TurnRequest};
use zenro_contract::turn_input::{IMAGE_MIMES, SteerInput, TurnImage};

/* Claude's API refuses larger inline images */
const INLINE_IMAGE_CAP: u64 = 5 * 1024 * 1024;

pub struct TurnInput {
    pub request: TurnRequest,
    /* the first prompt's message content */
    pub content: Value,
    pub steers: mpsc::Receiver<SteerInput>,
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
