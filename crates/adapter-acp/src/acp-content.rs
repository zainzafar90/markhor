use serde_json::{Value, json};
use zenro_contract::adapter::TurnRequest;

use crate::acp_init::AgentCaps;

/* text first; an image the agent cannot take rides as its saved path */
pub fn prompt_blocks(request: &TurnRequest, caps: &AgentCaps) -> Result<Vec<Value>, String> {
    let mut blocks = vec![json!({ "type": "text", "text": request.text })];

    for image in &request.images {
        if !caps.image {
            blocks.push(json!({ "type": "text", "text": image.path_note() }));

            continue;
        }

        let data = image
            .base64()
            .map_err(|error| format!("cannot read the attached image {}: {error}", image.name))?;

        blocks.push(json!({ "type": "image", "data": data, "mimeType": image.mime }));
    }

    Ok(blocks)
}

#[cfg(test)]
#[path = "acp-content-tests.rs"]
mod tests;
