use serde::Deserialize;
use zenro_contract::usage::Usage;

/* stream-json input_tokens excludes cache reads and writes */
#[derive(Debug, Default, Deserialize)]
pub struct UsageBody {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_read_input_tokens: Option<u64>,
    #[serde(default)]
    pub cache_creation_input_tokens: Option<u64>,
    #[serde(default)]
    pub cache_creation: Option<CacheCreation>,
}

#[derive(Debug, Default, Deserialize)]
pub struct CacheCreation {
    #[serde(default)]
    pub ephemeral_5m_input_tokens: Option<u64>,
    #[serde(default)]
    pub ephemeral_1h_input_tokens: Option<u64>,
}

pub fn turn_usage(body: &UsageBody, total_cost_usd: Option<f64>) -> Usage {
    let split = body.cache_creation.as_ref();

    Usage {
        uncached_input_tokens: body.input_tokens,
        cache_read_tokens: body.cache_read_input_tokens,
        cache_write_tokens: body.cache_creation_input_tokens,
        cache_write_5m_tokens: split.and_then(|split| split.ephemeral_5m_input_tokens),
        cache_write_1h_tokens: split.and_then(|split| split.ephemeral_1h_input_tokens),
        output_tokens: body.output_tokens,
        reported_cost_usd: total_cost_usd,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usage(json: &str, cost: Option<f64>) -> Usage {
        turn_usage(&serde_json::from_str(json).unwrap(), cost)
    }

    #[test]
    fn split_writes_and_cost_map_exactly() {
        let body = r#"{"input_tokens":4,"cache_creation_input_tokens":6420,
            "cache_read_input_tokens":13896,"output_tokens":5,
            "cache_creation":{"ephemeral_1h_input_tokens":6000,"ephemeral_5m_input_tokens":420}}"#;

        assert_eq!(
            usage(body, Some(0.0412)),
            Usage {
                uncached_input_tokens: 4,
                cache_read_tokens: Some(13896),
                cache_write_tokens: Some(6420),
                cache_write_5m_tokens: Some(420),
                cache_write_1h_tokens: Some(6000),
                output_tokens: 5,
                reported_cost_usd: Some(0.0412),
            }
        );
    }

    #[test]
    fn unsplit_or_missing_counts_stay_unknown() {
        let unsplit = usage(
            r#"{"input_tokens":3,"cache_creation_input_tokens":9}"#,
            None,
        );
        let bare = usage(r#"{"input_tokens":3,"output_tokens":1}"#, None);

        assert_eq!(unsplit.cache_write_tokens, Some(9));
        assert_eq!(unsplit.cache_write_5m_tokens, None);
        assert_eq!(bare.cache_read_tokens, None);
        assert_eq!(bare.cache_write_tokens, None);
        assert_eq!(bare.reported_cost_usd, None);
    }
}
