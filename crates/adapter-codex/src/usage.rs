use markhor_contract::context_window::ContextFill;
use markhor_contract::usage::{TokenCounts, Usage, UsageCompleteness, UsageScope};
use serde_json::Value;

/* total is the thread's running sum; last one request */
#[derive(Debug, Default)]
pub struct UsageTrack {
    before_turn: Option<TokenCounts>,
    total: Option<TokenCounts>,
    children: bool,
    context: Option<ContextFill>,
}

impl UsageTrack {
    pub fn update(&mut self, params: &Value) {
        let (Some(total), Some(last)) = (
            params.pointer("/tokenUsage/total").map(counts),
            params.pointer("/tokenUsage/last").map(counts),
        ) else {
            return;
        };

        if self.before_turn.is_none() {
            self.before_turn = total.since(&last);
        }

        self.total = Some(total);
        self.context = last_fill(params);
    }

    /* the request before a compaction is stale */
    pub fn compacted(&mut self) {
        self.context = None;
    }

    /* a compact turn's own request is the old context */
    pub fn context(&mut self, compacting: bool) -> Option<ContextFill> {
        self.context.take().filter(|_| !compacting)
    }

    /* a child thread's usage never reaches us */
    pub fn saw_child(&mut self) {
        self.children = true;
    }

    pub fn finish(&mut self) -> Option<Usage> {
        let total = self.total.take()?;
        let completeness = if self.children {
            UsageCompleteness::ChildrenUnknown
        } else {
            UsageCompleteness::Complete
        };

        Some(Usage {
            scope: UsageScope::SelfOnly,
            completeness,
            run: self
                .before_turn
                .take()
                .and_then(|before| total.since(&before)),
            session: Some(total),
            models: Vec::new(),
        })
    }
}

/* last is one request: its whole prompt and reply */
fn last_fill(params: &Value) -> Option<ContextFill> {
    let last = params.pointer("/tokenUsage/last")?;
    let count = |key: &str| last.get(key).and_then(Value::as_u64);
    let used_tokens = count("totalTokens")
        .filter(|total| *total > 0)
        .or_else(|| Some(count("inputTokens")? + count("outputTokens")?))?;
    let window_tokens = params
        .pointer("/tokenUsage/modelContextWindow")
        .and_then(Value::as_u64)
        .filter(|window| *window > 0);

    Some(ContextFill {
        used_tokens,
        window_tokens,
    })
}

/* Codex inputTokens includes cache reads and writes */
fn counts(breakdown: &Value) -> TokenCounts {
    let count = |key: &str| breakdown.get(key).and_then(Value::as_u64);
    let read = count("cachedInputTokens");
    let written = count("cacheWriteInputTokens");
    let input = count("inputTokens").unwrap_or(0);
    let cached = read.unwrap_or(0) + written.unwrap_or(0);

    if cached > input {
        tracing::warn!(
            input,
            cached,
            "codex reported more cached than input tokens"
        );
    }

    TokenCounts {
        uncached_input_tokens: input.saturating_sub(cached),
        cache_read_tokens: read,
        cache_write_tokens: written,
        cache_write_5m_tokens: None,
        cache_write_1h_tokens: None,
        output_tokens: count("outputTokens").unwrap_or(0),
        reported_cost_usd: None,
    }
}
