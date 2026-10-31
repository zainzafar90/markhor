use markhor_contract::block::{Block, BlockKind, BlockPage};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{BlockId, CommandId};

use crate::chat::chat_delivery_kit::Rig;
use crate::ffi::ffi_records_chat::{RowBody, SendState};

/* the server's row for a command, as a page of blocks would carry it */
pub fn user_block(id: CommandId, text: &str, status: CommandStatus) -> Block {
    Block {
        block_id: BlockId(format!("cmd:{id}")),
        ordinal: 1,
        command_id: Some(id),
        run_id: None,
        rewound: None,
        kind: BlockKind::UserText {
            text: text.into(),
            status,
            recovery: None,
            attachments: Vec::new(),
            sent_at: None,
            bookmarked: false,
        },
    }
}

pub fn page_of(blocks: &[Block]) -> BlockPage {
    serde_json::from_value(serde_json::json!({
        "environment_id": "01920000-0000-7000-8000-000000000001",
        "journal_generation": 1, "seq": 1, "next_before": null,
        "blocks": serde_json::to_value(blocks).unwrap(),
    }))
    .unwrap()
}

/* the server holds the command, shown the way a synced page shows it */
pub fn server_has(rig: &Rig, id: CommandId, text: &str, status: CommandStatus) {
    rig.ctx
        .install_page(page_of(&[user_block(id, text, status)]));
}

/* the state of the user row the screen would show for this command */
pub fn row_state(rig: &Rig, id: &CommandId) -> Option<SendState> {
    match rig
        .ctx
        .lock()
        .rows
        .get(&format!("cmd:{id}"))
        .map(|row| &row.body)
    {
        Some(RowBody::User { state, .. }) => Some(*state),
        _ => None,
    }
}
