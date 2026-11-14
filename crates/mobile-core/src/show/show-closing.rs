use markhor_contract::block::{Block, BlockKind};
use markhor_contract::event::RunEndStatus;

use crate::ffi::ffi_records_show::{ClosingBox, ClosingReply};
use crate::show::show_command_id::reply_command_id;
use crate::show::show_output::{NEXT_STEP_TOOL, read_next_step};

fn is_next_step(block: &Block, run: &Option<markhor_contract::ids::RunId>) -> bool {
    matches!(&block.kind, BlockKind::Tool { name, .. } if name == NEXT_STEP_TOOL)
        && block.run_id == *run
}

/* last next_step of the newest completed turn, if unanswered */
pub fn closing_box<'a>(blocks: impl Iterator<Item = &'a Block>) -> Option<ClosingBox> {
    let live: Vec<&Block> = blocks.filter(|block| block.rewound.is_none()).collect();
    let end = live
        .iter()
        .rev()
        .find(|block| matches!(block.kind, BlockKind::RunStatus { .. }))?;

    match end.kind {
        BlockKind::RunStatus {
            status: RunEndStatus::Completed,
            ..
        } if end.run_id.is_some() => {}
        _ => return None,
    }

    let at = live
        .iter()
        .rposition(|block| is_next_step(block, &end.run_id))?;
    let step = read_next_step(live[at])?;
    let sent_after = live[at..]
        .iter()
        .any(|block| matches!(block.kind, BlockKind::UserText { .. }));

    if sent_after {
        return None;
    }

    let block_id = live[at].block_id.0.clone();
    let replies = step
        .replies
        .into_iter()
        .enumerate()
        .map(|(index, text)| ClosingReply {
            command_id: reply_command_id(&block_id, index),
            text,
        })
        .collect();

    Some(ClosingBox {
        block_id,
        recap: step.recap,
        question: step.question,
        replies,
    })
}
