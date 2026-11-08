use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::ResolveAction;
use markhor_contract::ids::CommandId;
use markhor_contract::reconcile::{ReconcileOutcome, RecoveryNote};

use crate::chat::chat_blocks::BlockIndex;
use crate::chat::chat_fold::{user_block, with_status};

/* same text the server stores */
const CANCELLED_UNKNOWN: &str = "its run was unknown when you cancelled";

pub fn resolved(
    index: &BlockIndex,
    command: Option<CommandId>,
    action: ResolveAction,
) -> Vec<Block> {
    let was_unknown = matches!(
        user_block(index, command).map(|block| block.kind),
        Some(BlockKind::UserText {
            status: CommandStatus::DispatchUnknown,
            recovery: None,
            ..
        })
    );

    let next = match action {
        ResolveAction::Cancel => CommandStatus::Cancelled,
        ResolveAction::MarkDone => CommandStatus::Completed,
    };
    let mut blocks = with_status(index, command, next);

    if action == ResolveAction::Cancel && was_unknown {
        for block in &mut blocks {
            if let BlockKind::UserText { recovery, .. } = &mut block.kind {
                *recovery = Some(RecoveryNote {
                    outcome: ReconcileOutcome::Unknown,
                    evidence: CANCELLED_UNKNOWN.to_owned(),
                });
            }
        }
    }

    blocks
}
