use serde_json::Value;
use zenro_contract::usage::Usage;

/* each update's last covers new requests only */
pub fn add_usage(usage: &mut Option<Usage>, params: &Value) {
    let Some(last) = params.pointer("/tokenUsage/last") else {
        return;
    };

    let count = |key: &str| last.get(key).and_then(Value::as_u64);
    let read = count("cachedInputTokens");
    let written = count("cacheWriteInputTokens");
    let usage = usage.get_or_insert_with(Usage::default);

    usage.uncached_input_tokens += uncached(count("inputTokens"), read, written);
    usage.output_tokens += count("outputTokens").unwrap_or(0);
    usage.cache_read_tokens = add(usage.cache_read_tokens, read);
    usage.cache_write_tokens = add(usage.cache_write_tokens, written);
}

/* Codex inputTokens includes cache reads and writes */
fn uncached(input: Option<u64>, read: Option<u64>, written: Option<u64>) -> u64 {
    let input = input.unwrap_or(0);
    let cached = read.unwrap_or(0) + written.unwrap_or(0);

    if cached > input {
        tracing::warn!(
            input,
            cached,
            "codex reported more cached than input tokens"
        );
    }

    input.saturating_sub(cached)
}

fn add(total: Option<u64>, more: Option<u64>) -> Option<u64> {
    match (total, more) {
        (None, None) => None,
        (total, more) => Some(total.unwrap_or(0) + more.unwrap_or(0)),
    }
}
