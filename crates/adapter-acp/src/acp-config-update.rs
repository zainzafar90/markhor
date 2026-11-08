/* ported from T3 Code (MIT): packages/provider-acp/src/server/AcpSessionRuntime.ts */
use serde_json::Value;

/* current value of the option in a category */
pub fn config_current<'a>(update: &'a Value, category: &str) -> Option<&'a str> {
    update
        .get("configOptions")?
        .as_array()?
        .iter()
        .find(|option| option.get("category").and_then(Value::as_str) == Some(category))?
        .get("currentValue")?
        .as_str()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_option_of_the_asked_category_gives_its_current_value() {
        let update = json!({ "configOptions": [
            { "id": "a", "category": "mode", "currentValue": "plan" },
            { "id": "b", "category": "model", "currentValue": "deep" },
        ]});

        assert_eq!(config_current(&update, "model"), Some("deep"));
        assert_eq!(config_current(&update, "mode"), Some("plan"));
        assert_eq!(config_current(&update, "thought"), None);
        assert_eq!(config_current(&json!({}), "model"), None);
    }
}
