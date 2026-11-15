use serde::{Deserialize, Serialize};

use crate::context_window::is_compact_command;
use crate::harness::Harness;
use crate::ids::EnvironmentId;

/* Claude's subscription cache is 1 h; 70 min as T3 uses */
pub const CLAUDE_CACHE_LIFETIME_MS: i64 = 70 * 60_000;

/* T3's COMPACTION_SUGGESTION_MIN_TOKENS: below it a re-read is cheap */
pub const IDLE_COMPACT_MIN_TOKENS: u64 = 200_000;

/* T3's beta "before the cache expires" needs a timer: not offered */
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IdleCompaction {
    #[default]
    OnReturn,
    Never,
}

impl IdleCompaction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OnReturn => "on_return",
            Self::Never => "never",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "on_return" => Some(Self::OnReturn),
            "never" => Some(Self::Never),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdleCompactionSetting {
    pub mode: IdleCompaction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct IdleCompactionReply {
    pub environment_id: EnvironmentId,
    pub mode: IdleCompaction,
}

pub struct IdleFacts<'a> {
    pub mode: IdleCompaction,
    pub harness: Harness,
    pub text: &'a str,
    /* the person chose to send this one as is */
    pub skipped: bool,
    /* absent: the chat never ran */
    pub last_model_at_ms: Option<i64>,
    /* absent: size unknown */
    pub context_tokens: Option<u64>,
    pub now_ms: i64,
}

/* the tokens a compaction would shrink, or none: send as is */
pub fn idle_compaction_tokens(facts: &IdleFacts<'_>) -> Option<u64> {
    let tokens = facts
        .context_tokens
        .filter(|tokens| *tokens >= IDLE_COMPACT_MIN_TOKENS)?;
    let last = facts.last_model_at_ms?;

    let wanted = facts.mode == IdleCompaction::OnReturn
        && facts.harness == Harness::Claude
        && !facts.skipped
        && !is_compact_command(facts.text)
        && facts.now_ms - last >= CLAUDE_CACHE_LIFETIME_MS;

    wanted.then_some(tokens)
}

#[cfg(test)]
#[path = "idle-compaction-tests.rs"]
mod tests;
