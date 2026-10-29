use zenro_contract::block::{Block, BlockKind};

use crate::chat::chat_state::ChatState;
use crate::ffi::ffi_records_chat::{AttachmentView, RowBody};

pub fn is_tool(block: &Block) -> bool {
    matches!(block.kind, BlockKind::Tool { .. })
}

pub fn pending_row(state: &ChatState, id: &str, index: usize) -> (String, RowBody) {
    let pending = &state.live.pending[index];

    (
        format!("cmd:{id}"),
        RowBody::User {
            text: pending.command.text.clone(),
            attachments: pending
                .command
                .attachments
                .iter()
                .map(|each| AttachmentView {
                    attachment_id: each.to_string(),
                    name: "attachment".to_owned(),
                    mime: String::new(),
                    is_image: false,
                    size: 0,
                })
                .collect(),
            state: pending.state,
            command_id: Some(id.to_owned()),
            sent_at: None,
        },
    )
}

/* where the rows for blocks from this ordinal start */
pub fn splice_start(state: &ChatState, from: u64) -> (u64, usize) {
    let live = &state.live;
    let mut start = from;

    if live.blocks.ordered_from(start).next().is_some_and(is_tool) {
        while let Some(prev) = live.blocks.before(start).filter(|prev| is_tool(prev)) {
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
