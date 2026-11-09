use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::CommandStatus;
use markhor_contract::share::ShareRequest;

use crate::share::question::is_settled_question;

fn is_user(block: &Block) -> bool {
    matches!(block.kind, BlockKind::UserText { .. })
}

/* hidden: rewound, unsent, and decisions */
pub fn is_visible(block: &Block) -> bool {
    if block.rewound.is_some() {
        return false;
    }

    match &block.kind {
        BlockKind::UserText { status, .. } => !matches!(
            status,
            CommandStatus::Queued | CommandStatus::Cancelled | CommandStatus::Steering
        ),
        BlockKind::Approval { .. } | BlockKind::Question { .. } => false,
        _ => true,
    }
}

pub fn selected<'a>(blocks: &'a [Block], request: &ShareRequest) -> Vec<&'a Block> {
    let visible: Vec<&Block> = blocks
        .iter()
        .filter(|block| is_visible(block) || is_settled_question(block))
        .collect();
    let end = request.to_ordinal.and_then(|to| {
        visible
            .iter()
            .find(|block| is_user(block) && block.ordinal > to)
            .map(|block| block.ordinal)
    });

    visible
        .into_iter()
        .filter(|block| block.ordinal >= request.from_ordinal.unwrap_or(0))
        .filter(|block| end.is_none_or(|end| block.ordinal < end))
        .collect()
}
