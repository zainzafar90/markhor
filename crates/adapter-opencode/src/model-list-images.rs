/* ported from T3 Code (MIT): packages/provider-opencode/src/server/openCode2Catalog.test.ts */
use serde_json::Value;

/* no input list means unknown, not false */
pub(crate) fn accepts_images(item: &Value) -> Option<bool> {
    let input = item.get("capabilities")?.get("input")?.as_array()?;

    Some(input.iter().any(|kind| kind.as_str() == Some("image")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn input_modalities_decide_image_support() {
        let with =
            json!({ "capabilities": { "tools": true, "input": ["text", "image", "video"] } });
        let without = json!({ "capabilities": { "input": ["text"] } });

        assert_eq!(accepts_images(&with), Some(true));
        assert_eq!(accepts_images(&without), Some(false));
        assert_eq!(accepts_images(&json!({ "capabilities": {} })), None);
        assert_eq!(accepts_images(&json!({})), None);
        assert_eq!(
            accepts_images(&json!({ "capabilities": { "input": "image" } })),
            None
        );
    }
}
