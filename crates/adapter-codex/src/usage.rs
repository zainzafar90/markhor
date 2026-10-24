use serde_json::Value;
use zenro_contract::event::Usage;

/* each update's last covers new requests only */
pub fn add_usage(usage: &mut Option<Usage>, params: &Value) {
    let Some(last) = params.pointer("/tokenUsage/last") else {
        return;
    };

    let count = |key: &str| last.get(key).and_then(Value::as_u64);
    let usage = usage.get_or_insert(Usage {
        input_tokens: 0,
        output_tokens: 0,
        cache_read_tokens: None,
        cache_write_tokens: None,
    });

    usage.input_tokens += count("inputTokens").unwrap_or(0);
    usage.output_tokens += count("outputTokens").unwrap_or(0);
    usage.cache_read_tokens = add(usage.cache_read_tokens, count("cachedInputTokens"));
    usage.cache_write_tokens = add(usage.cache_write_tokens, count("cacheWriteInputTokens"));
}

fn add(total: Option<u64>, more: Option<u64>) -> Option<u64> {
    match (total, more) {
        (None, None) => None,
        (total, more) => Some(total.unwrap_or(0) + more.unwrap_or(0)),
    }
}
