use markhor_contract::idle_compaction::IDLE_COMPACT_MIN_TOKENS;

use crate::chat::chat_cache_notice::{IdleNotice, idle_notice, read_again_text, will_compact_text};
use crate::ffi::ffi_records::AgentKind;
use crate::ffi::ffi_records_shared_settings::IdleMode;

/* the one line above the composer */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CacheNoticeView {
    pub text: String,
    /* true: the server compacts before sending, so offer "Send without compacting" */
    pub compacts_first: bool,
}

/* same rule as the server's idle_compaction_tokens; none: mode not loaded yet */
pub fn compacts_before_sending(
    mode: Option<IdleMode>,
    agent: AgentKind,
    notice: IdleNotice,
) -> bool {
    mode == Some(IdleMode::OnReturn)
        && agent == AgentKind::Claude
        && notice.tokens >= IDLE_COMPACT_MIN_TOKENS
}

#[uniffi::export]
pub fn cache_notice(
    agent: AgentKind,
    last_model_at: Option<String>,
    context_tokens: Option<u64>,
    now_ms: i64,
    dismissed_for: Option<String>,
    mode: Option<IdleMode>,
) -> Option<CacheNoticeView> {
    let notice = idle_notice(
        agent,
        last_model_at.as_deref(),
        context_tokens,
        now_ms,
        dismissed_for.as_deref(),
    )?;

    if compacts_before_sending(mode, agent, notice) {
        return Some(CacheNoticeView {
            text: will_compact_text(notice),
            compacts_first: true,
        });
    }

    Some(CacheNoticeView {
        text: read_again_text(notice),
        compacts_first: false,
    })
}

#[cfg(test)]
#[path = "chat-idle-notice-tests.rs"]
mod tests;
