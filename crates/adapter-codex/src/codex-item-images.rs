use markhor_contract::adapter::AdapterEvent;
use markhor_contract::tool_image::{MAX_TOOL_IMAGES, ToolImage};
use serde_json::Value;

use crate::items::ToolItem;

/* MCP image blocks; bad parts are dropped */
pub fn images_event(tool: &ToolItem) -> Option<AdapterEvent> {
    let images: Vec<ToolImage> = tool
        .item
        .pointer("/result/content")?
        .as_array()?
        .iter()
        .filter(|block| block.get("type").and_then(Value::as_str) == Some("image"))
        .filter_map(|block| {
            ToolImage::from_base64(
                block.get("mimeType")?.as_str()?,
                block.get("data")?.as_str()?,
            )
        })
        .take(MAX_TOOL_IMAGES)
        .collect();

    (!images.is_empty()).then(|| AdapterEvent::ToolImages {
        tool_id: tool.id.clone(),
        images,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::items::tool_item;

    #[test]
    fn an_mcp_image_block_becomes_tool_images() {
        let item = json!({
            "type": "mcpToolCall", "id": "m1", "server": "s", "tool": "shot", "status": "completed",
            "result": { "content": [
                { "type": "text", "text": "ok" },
                { "type": "image", "data": "aGk=", "mimeType": "image/png" },
                { "type": "image", "data": "!!", "mimeType": "image/png" },
            ] },
        });
        let Some(AdapterEvent::ToolImages { images, .. }) =
            images_event(&tool_item(&item).unwrap())
        else {
            panic!("expected images");
        };

        assert_eq!(images.len(), 1);
        assert_eq!(images[0].data, b"hi");
    }

    #[test]
    fn a_text_only_result_has_no_images() {
        let item = json!({
            "type": "mcpToolCall", "id": "m1", "status": "completed",
            "result": { "content": [{ "type": "text", "text": "ok" }] },
        });

        assert!(images_event(&tool_item(&item).unwrap()).is_none());
    }
}
