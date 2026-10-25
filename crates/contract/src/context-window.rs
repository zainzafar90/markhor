use serde::{Deserialize, Serialize};

use crate::ids::BlockId;

/* the agent's own compaction, queued like a message */
pub const COMPACT_COMMAND: &str = "/compact";

pub fn is_compact_command(text: &str) -> bool {
    text.trim() == COMPACT_COMMAND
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
