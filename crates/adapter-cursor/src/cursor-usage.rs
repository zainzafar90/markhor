use markhor_contract::usage::{ModelUsage, TokenCounts, Usage, UsageCompleteness, UsageScope};
use serde_json::Value;

/* the result record's usage; None: absent or incomplete */
pub fn counts_of(result: &Value) -> Option<TokenCounts> {
    let usage = result.get("usage")?;
    let count = |key: &str| usage.get(key).and_then(Value::as_u64);

    Some(TokenCounts {
        uncached_input_tokens: count("inputTokens")?,
        cache_read_tokens: count("cacheReadTokens"),
        cache_write_tokens: count("cacheWriteTokens"),
        cache_write_5m_tokens: None,
        cache_write_1h_tokens: None,
        output_tokens: count("outputTokens")?,
        reported_cost_usd: None,
    })
}

/* sub-agent spend is not known to be in the run's counts */
pub fn usage_of(run: TokenCounts, model: &str) -> Usage {
    Usage {
        scope: UsageScope::SelfOnly,
        completeness: UsageCompleteness::ChildrenUnknown,
        run: Some(run),
        session: None,
        models: vec![ModelUsage {
            model: model.to_owned(),
            run: Some(run),
            session: None,
        }],
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_four_cursor_counts_map_and_cost_stays_unreported() {
        let result = json!({ "usage": {
            "inputTokens": 182, "outputTokens": 13,
            "cacheReadTokens": 15360, "cacheWriteTokens": 0 } });
        let counts = counts_of(&result).unwrap();

        assert_eq!(counts.uncached_input_tokens, 182);
        assert_eq!(counts.cache_read_tokens, Some(15360));
        assert_eq!(counts.cache_write_tokens, Some(0));
        assert_eq!(counts.output_tokens, 13);
        assert_eq!(counts.reported_cost_usd, None);
        assert_eq!(usage_of(counts, "Auto").models[0].model, "Auto");
    }

    #[test]
    fn missing_or_partial_usage_is_unknown_not_zero() {
        assert!(counts_of(&json!({})).is_none());
        assert!(counts_of(&json!({ "usage": { "inputTokens": 1 } })).is_none());
    }
}
