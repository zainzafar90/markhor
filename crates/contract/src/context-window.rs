use serde::{Deserialize, Serialize};

use crate::ids::BlockId;

/* the agent's own compaction, queued like a message */
pub const COMPACT_COMMAND: &str = "/compact";

pub fn is_compact_command(text: &str) -> bool {
    text.trim() == COMPACT_COMMAND
}

/* who started it; auto is the agent's own */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompactTrigger {
    Manual,
    Auto,
    /* before the next message after an idle spell */
    Idle,
}

impl CompactTrigger {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::Auto => "auto",
            Self::Idle => "idle",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "manual" => Some(Self::Manual),
            "auto" => Some(Self::Auto),
            "idle" => Some(Self::Idle),
            _ => None,
        }
    }

    pub fn of_command(manual: bool) -> Self {
        match manual {
            true => Self::Manual,
            false => Self::Auto,
        }
    }
}

/* window null: the agent did not say */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextFill {
    pub used_tokens: u64,
    pub window_tokens: Option<u64>,
}

/* null: the agent did not report it */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Compaction {
    pub before_tokens: Option<u64>,
    pub after_tokens: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Compacted {
    pub block_id: BlockId,
    #[serde(flatten)]
    pub compaction: Compaction,
    /* absent on events journaled before it was added */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trigger: Option<CompactTrigger>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_bare_compact_is_the_command() {
        assert!(is_compact_command("/compact"));
        assert!(is_compact_command("  /compact\n"));
        assert!(!is_compact_command("/compact focus on tests"));
        assert!(!is_compact_command("please /compact"));
    }
}
