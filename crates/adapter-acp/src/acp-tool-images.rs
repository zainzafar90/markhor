use markhor_contract::tool_image::{MAX_TOOL_IMAGES, ToolImage};
use serde_json::Value;

/* bad parts are dropped; the text stays */
pub fn tool_images(update: &Value) -> Vec<ToolImage> {
    let Some(items) = update.get("content").and_then(Value::as_array) else {
        return Vec::new();
    };

    items
        .iter()
        .filter(|item| item.get("type").and_then(Value::as_str) == Some("content"))
        .filter_map(|item| image_block(item.get("content")?))
        .take(MAX_TOOL_IMAGES)
        .collect()
}

fn image_block(block: &Value) -> Option<ToolImage> {
    if block.get("type")?.as_str()? != "image" {
        return None;
    }

    ToolImage::from_base64(
        block.get("mimeType")?.as_str()?,
        block.get("data")?.as_str()?,
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn update(parts: Vec<Value>) -> Value {
        json!({ "content": parts })
    }

    fn image(data: &str) -> Value {
        json!({ "type": "content", "content": { "type": "image", "data": data, "mimeType": "image/png" } })
    }

    #[test]
    fn a_content_image_is_decoded() {
        let images = tool_images(&update(vec![image("aGk=")]));

        assert_eq!(images.len(), 1);
        assert_eq!(images[0].media_type, "image/png");
        assert_eq!(images[0].data, b"hi");
    }

    #[test]
    fn bad_base64_and_text_parts_are_dropped() {
        let text = json!({ "type": "content", "content": { "type": "text", "text": "x" } });

        assert!(tool_images(&update(vec![image("!!"), text])).is_empty());
    }

    #[test]
    fn nine_images_keep_the_first_four() {
        let parts = (0..9).map(|_| image("aGk=")).collect();

        assert_eq!(tool_images(&update(parts)).len(), MAX_TOOL_IMAGES);
    }

    #[test]
    fn an_update_without_content_has_none() {
        assert!(tool_images(&json!({})).is_empty());
    }
}
