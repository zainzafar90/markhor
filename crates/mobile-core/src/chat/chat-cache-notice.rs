use markhor_contract::idle_compaction::{CLAUDE_CACHE_LIFETIME_MS, IDLE_COMPACT_MIN_TOKENS};
use markhor_contract::unix_time::unix_millis;

use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_shared_settings::IdleMode;

const MINUTE_MS: i64 = 60_000;
const HOUR_MS: i64 = 60 * MINUTE_MS;
const DAY_MS: i64 = 24 * HOUR_MS;

/* below this, mostly the agent's own prompt */
pub const NOTICE_MIN_TOKENS: u64 = 50_000;

/* none: lifetime unknown, so no notice */
fn lifetime_ms(agent: AgentKind) -> Option<i64> {
    (agent == AgentKind::Claude).then_some(CLAUDE_CACHE_LIFETIME_MS)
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
pub fn format_tokens(count: u64) -> String {
    #[allow(clippy::cast_precision_loss)]
    let each = count as f64;

    match count {
        0..1_000 => count.to_string(),
        1_000..10_000 => format!("{}K", trimmed(each / 1_000.0)),
        10_000..1_000_000 => format!("{}K", (each / 1_000.0).round()),
        _ => format!("{}M", trimmed(each / 1_000_000.0)),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdleNotice {
    pub idle_ms: i64,
    pub tokens: u64,
}

pub fn idle_notice(
    agent: AgentKind,
    last_model_at: Option<&str>,
    context_tokens: Option<u64>,
    now_ms: i64,
    dismissed_for: Option<&str>,
) -> Option<IdleNotice> {
    let lifetime = lifetime_ms(agent)?;
    let last = last_model_at?;
    let tokens = context_tokens?;

    if dismissed_for == Some(last) || tokens < NOTICE_MIN_TOKENS {
        return None;
    }

    let idle_ms = now_ms - unix_millis(last)?;

    (idle_ms >= lifetime).then_some(IdleNotice { idle_ms, tokens })
}

/* a read, not a price: no money claim */
pub fn read_again_text(notice: IdleNotice, mode: Option<IdleMode>) -> String {
    let read = format!(
        "This chat has been idle for {}. The next message may re-read about {} tokens of context.",
        idle_label(notice.idle_ms),
        format_tokens(notice.tokens)
    );

    /* below the floor, "on return" does nothing */
    if mode == Some(IdleMode::OnReturn) {
        return format!(
            "{read} Below {} tokens it is not compacted on return.",
            format_tokens(IDLE_COMPACT_MIN_TOKENS)
        );
    }

    read
}

/* same words as the web's idleCompactionText */
pub fn will_compact_text(notice: IdleNotice) -> String {
    format!(
        "Idle {} \u{b7} will compact about {} tokens before sending",
        idle_label(notice.idle_ms),
        format_tokens(notice.tokens)
    )
}

#[cfg(test)]
#[path = "chat-cache-notice-tests.rs"]
mod tests;
