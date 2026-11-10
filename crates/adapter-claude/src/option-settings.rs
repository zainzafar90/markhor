use markhor_contract::agent_options::AgentOptions;
use serde_json::{Map, Value};

/* ported from T3 Code (MIT): apps/server/src/claudeModelOptions.ts */
const FAST_SINCE: (u32, u32) = (4, 5);

/* "claude-opus-4-5-20251101" -> (4, 5); dates are not minors */
fn opus_version(model: &str) -> Option<(u32, u32)> {
    let mut parts = model.strip_prefix("claude-opus-")?.split('-');
    let major = parts.next()?.parse().ok()?;
    let minor = parts
        .next()
        .filter(|part| part.len() <= 2)
        .and_then(|part| part.parse().ok())
        .unwrap_or(0);

    Some((major, minor))
}

fn base(model: &str) -> &str {
    model.split('[').next().unwrap_or(model)
}

pub fn has_fast_mode(model: &str) -> bool {
    let model = base(model);

    model == "opus" || opus_version(model).is_some_and(|version| version >= FAST_SINCE)
}

/* newer models take effort instead */
pub fn has_thinking_switch(model: &str) -> bool {
    base(model).starts_with("claude-haiku-4-5")
}

/* Claude Code settings keys; unknown models get none */
pub fn option_settings(options: AgentOptions, model: Option<&str>) -> Map<String, Value> {
    let mut settings = Map::new();
    let Some(model) = model else {
        return settings;
    };

    if let Some(fast) = options.fast_mode.filter(|_| has_fast_mode(model)) {
        settings.insert("fastMode".to_owned(), Value::Bool(fast));
    }

    if let Some(thinking) = options.thinking.filter(|_| has_thinking_switch(model)) {
        settings.insert("alwaysThinkingEnabled".to_owned(), Value::Bool(thinking));
    }

    settings
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOTH: AgentOptions = AgentOptions {
        fast_mode: Some(true),
        thinking: Some(false),
    };

    fn keys(model: Option<&str>) -> String {
        Value::Object(option_settings(BOTH, model)).to_string()
    }

    #[test]
    fn opus_four_five_and_later_take_fast_mode() {
        for model in [
            "opus",
            "opus[1m]",
            "claude-opus-4-5",
            "claude-opus-5-5",
            "claude-opus-5",
        ] {
            assert_eq!(keys(Some(model)), r#"{"fastMode":true}"#, "{model}");
        }

        for model in [
            "claude-opus-4-1",
            "claude-opus-4-20250514",
            "sonnet",
            "opusplan",
        ] {
            assert_eq!(keys(Some(model)), "{}", "{model}");
        }

        assert_eq!(
            keys(Some("claude-opus-4-5-20251101")),
            r#"{"fastMode":true}"#
        );
    }

    #[test]
    fn only_haiku_four_five_takes_the_thinking_switch() {
        assert_eq!(
            keys(Some("claude-haiku-4-5-20251001")),
            r#"{"alwaysThinkingEnabled":false}"#
        );
        assert_eq!(keys(Some("haiku")), "{}");
    }

    #[test]
    fn default_options_or_an_unknown_model_add_nothing() {
        assert!(option_settings(AgentOptions::default(), Some("opus")).is_empty());
        assert!(option_settings(BOTH, None).is_empty());
        assert!(option_settings(BOTH, Some("default")).is_empty());
    }
}
