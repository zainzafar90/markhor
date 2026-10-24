use serde_json::Value;

/* input excludes cache; output excludes reasoning */
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tokens {
    pub input: u64,
    pub output: u64,
    pub reasoning: u64,
    pub cache: Option<(u64, u64)>,
    pub cost: Option<f64>,
}

/* TokenUsage.Info; malformed counts are dropped */
pub fn tokens(value: &Value, cost: Option<&Value>) -> Option<Tokens> {
    let input = value.get("input")?.as_u64()?;
    let output = value.get("output")?.as_u64()?;
    let reasoning = match value.get("reasoning") {
        Some(reasoning) => reasoning.as_u64()?,
        None => 0,
    };

    let cache = value.get("cache").and_then(|cache| {
        let read = cache.get("read")?.as_u64()?;
        let write = cache.get("write")?.as_u64()?;

        Some((read, write))
    });

    Some(Tokens {
        input,
        output,
        reasoning,
        cache,
        cost: cost.and_then(Value::as_f64),
    })
}

/* Tool.Content: text items only */
pub fn content_text(content: &Value) -> String {
    let Some(items) = content.as_array() else {
        return String::new();
    };

    items
        .iter()
        .filter_map(|item| item.get("text").and_then(Value::as_str))
        .collect::<Vec<_>>()
        .join("\n")
}

/* Session.StructuredError may carry an empty message */
pub fn error_text(error: &Value) -> Option<String> {
    if let Some(text) = error.as_str() {
        return Some(text.to_owned()).filter(|text| !text.is_empty());
    }

    let message = error.get("message").and_then(Value::as_str);
    let kind = error.get("type").and_then(Value::as_str);

    message
        .filter(|message| !message.is_empty())
        .or(kind)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

pub fn model_name(model: &Value) -> Option<String> {
    let provider = model.get("providerID")?.as_str()?;
    let id = model.get("id")?.as_str()?;

    (!provider.is_empty() && !id.is_empty()).then(|| format!("{provider}/{id}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn tokens_keep_cache_and_cost_only_when_reported() {
        let full =
            json!({"input": 10, "output": 2, "reasoning": 3, "cache": {"read": 4, "write": 1}});

        assert_eq!(
            tokens(&full, Some(&json!(0.25))),
            Some(Tokens {
                input: 10,
                output: 2,
                reasoning: 3,
                cache: Some((4, 1)),
                cost: Some(0.25),
            })
        );

        let bare = tokens(&json!({"input": 1, "output": 2}), None).unwrap();

        assert_eq!((bare.cache, bare.cost, bare.reasoning), (None, None, 0));
        assert_eq!(tokens(&json!("12"), None), None);
        assert_eq!(tokens(&json!({"input": -1, "output": 2}), None), None);
        assert_eq!(
            tokens(&json!({"input": 1, "output": 2, "reasoning": "x"}), None),
            None
        );
    }

    #[test]
    fn errors_fall_back_to_their_type() {
        assert_eq!(
            error_text(&json!({"type": "provider.auth", "message": ""})).as_deref(),
            Some("provider.auth")
        );
        assert_eq!(
            error_text(&json!({"type": "x", "message": "Rate limited"})).as_deref(),
            Some("Rate limited")
        );
        assert_eq!(error_text(&Value::Null), None);
    }

    #[test]
    fn content_and_model_read_their_shapes() {
        let content =
            json!([{"type": "text", "text": "a"}, {"type": "file"}, {"type": "text", "text": "b"}]);

        assert_eq!(content_text(&content), "a\nb");
        assert_eq!(
            model_name(&json!({"providerID": "opencode", "id": "muse"})).as_deref(),
            Some("opencode/muse")
        );
        assert_eq!(model_name(&json!({"providerID": "", "id": "muse"})), None);
    }
}
