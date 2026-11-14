use markhor_contract::block::{Block, BlockKind};

use crate::chat::chat_state::ChatState;
use crate::chat::chat_upload_track::phase_in;
use crate::ffi::ffi_records_chat::{AttachmentView, RowBody};

/* steps and thinking fold into one row */
pub fn is_step(block: &Block) -> bool {
    matches!(
        block.kind,
        BlockKind::Tool { .. } | BlockKind::Reasoning { .. }
    )
}

/* a run's end refolds earlier steps */
fn reopens_steps(block: &Block) -> bool {
    is_step(block) || matches!(block.kind, BlockKind::RunStatus { .. })
}

pub fn pending_row(state: &ChatState, id: &str, index: usize) -> (String, RowBody) {
    let pending = &state.live.pending[index];

    (
        format!("cmd:{id}"),
        RowBody::User {
            text: pending.command.text.clone(),
            attachments: pending
                .files
                .iter()
                .map(|each| AttachmentView {
                    attachment_id: each.attachment_id.clone(),
                    name: each.name.clone(),
                    mime: each.mime.clone(),
                    is_image: each.is_image,
                    size: each.size,
                    upload: phase_in(state, &each.attachment_id),
                })
                .collect(),
            state: pending.state,
            command_id: Some(id.to_owned()),
            sent_at: None,
            recovery: Vec::new(),
            agent: None,
        },
    )
}

pub fn splice_start(state: &ChatState, from: u64) -> (u64, usize) {
    let live = &state.live;
    let mut start = from;

    if live
        .blocks
        .ordered_from(start)
        .next()
        .is_some_and(reopens_steps)
    {
        while let Some(prev) = live.blocks.before(start).filter(|prev| is_step(prev)) {
            start = prev.ordinal;
        }
    }

    let mut probe = start;

    while let Some(prev) = live.blocks.before(probe) {
        let row = live
            .row_of
            .get(&prev.block_id.0)
            .and_then(|key| state.rows.position(key));

        if let Some(at) = row {
            return (start, at + 1);
        }

        probe = prev.ordinal;
    }

    (start, 0)
}
