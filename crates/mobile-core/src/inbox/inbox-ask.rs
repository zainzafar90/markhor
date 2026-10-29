use zenro_contract::block::{Block, BlockKind};
use zenro_contract::event::ApprovalStatus;
use zenro_contract::question::QuestionStatus;

use crate::ffi::ffi_records_ask::AllowBlock;

/* the server cuts summaries at 4096; a summary this long may be cut */
pub const ALLOW_BELOW_BYTES: usize = 4093;

/* the newest unanswered approval */
pub fn pending_approval(blocks: &[Block]) -> Option<&Block> {
    blocks
        .iter()
        .filter(|block| {
            matches!(
                &block.kind,
                BlockKind::Approval {
                    status: ApprovalStatus::Pending,
                    ..
                }
            )
        })
        .max_by_key(|block| block.ordinal)
}

/* the newest unanswered question */
pub fn pending_question(blocks: &[Block]) -> Option<&Block> {
    blocks
        .iter()
        .filter(|block| {
            matches!(
                &block.kind,
                BlockKind::Question {
                    status: QuestionStatus::Pending,
                    ..
                }
            )
        })
        .max_by_key(|block| block.ordinal)
}

/* allow needs the whole text, on a live connection */
pub fn allow_rule(summary_bytes: usize, live: bool) -> (bool, Option<AllowBlock>) {
    if summary_bytes >= ALLOW_BELOW_BYTES {
        return (false, Some(AllowBlock::TooLong));
    }

    if !live {
        return (false, Some(AllowBlock::NotLive));
    }

    (true, None)
}

#[cfg(test)]
#[path = "inbox-ask-tests.rs"]
mod tests;
