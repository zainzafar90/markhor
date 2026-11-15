use markhor_contract::unix_time::unix_millis;

use crate::ffi::ffi_records::AgentKind;

const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;
const DAY_MS: i64 = 24 * HOUR_MS;

/* subscription cache is 1 h; web uses 70 */
const CLAUDE_LIFETIME_MS: i64 = 70 * MINUTE_MS;

/* below this, mostly the agent's own prompt */
pub const NOTICE_MIN_TOKENS: u64 = 50_000;

/* none: lifetime unknown, so no notice */
fn lifetime_ms(agent: AgentKind) -> Option<i64> {
    (agent == AgentKind::Claude).then_some(CLAUDE_LIFETIME_MS)
}

fn idle_label(idle_ms: i64) -> String {
    if idle_ms < HOUR_MS {
        return format!("{} min", (idle_ms / MINUTE_MS).max(1));
    }

    if idle_ms < 2 * DAY_MS {
        return format!("{} h", idle_ms / HOUR_MS);
    }

    format!("{} days", idle_ms / DAY_MS)
}

fn trimmed(value: f64) -> String {
    format!("{value:.1}").trim_end_matches(".0").to_owned()
}

/* mirrors web formatTokens */
fn format_tokens(count: u64) -> String {
    #[allow(clippy::cast_precision_loss)]
    let each = count as f64;

    match count {
        0..1_000 => count.to_string(),
        1_000..10_000 => format!("{}K", trimmed(each / 1_000.0)),
        10_000..1_000_000 => format!("{}K", (each / 1_000.0).round()),
        _ => format!("{}M", trimmed(each / 1_000_000.0)),
    }
}

/* a read, not a price: no money claim */
#[uniffi::export]
pub fn cache_notice_text(
    agent: AgentKind,
    last_model_at: Option<String>,
    context_tokens: Option<u64>,
    now_ms: i64,
    dismissed_for: Option<String>,
) -> Option<String> {
    let lifetime = lifetime_ms(agent)?;
    let last = last_model_at?;
    let tokens = context_tokens?;

    if dismissed_for.as_deref() == Some(last.as_str()) || tokens < NOTICE_MIN_TOKENS {
        return None;
    }

    let idle = now_ms - unix_millis(&last)?;

    (idle >= lifetime).then(|| {
        format!(
            "This chat has been idle for {}. The next message may re-read about {} tokens of context.",
            idle_label(idle),
            format_tokens(tokens)
        )
    })
}

#[cfg(test)]
#[path = "chat-cache-notice-tests.rs"]
mod tests;
