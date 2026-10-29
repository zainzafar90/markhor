use rusqlite::{Connection, params};
use zenro_contract::event::Event;
use zenro_contract::ids::{BlockId, ConversationId, Seq, WorktreeId};
use zenro_contract::worktree_edit::FolderChanged;

use crate::conversation::create::chat_event;
use crate::history::block_write::{BlockRow, block_exists, insert_block};
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

/* the stored effect of a folder change; replay uses it too */
pub fn store_folder(
    conn: &Connection,
    chat: ConversationId,
    cwd: &str,
    worktree_id: Option<WorktreeId>,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET cwd = ?2, worktree_id = ?3 WHERE conversation_id = ?1",
        params![chat.to_string(), cwd, worktree_id.map(|id| id.to_string())],
    )?;

    Ok(())
}

/* journals the move so the timeline can show a divider; never commits */
pub fn change_folder(
    tx: &Connection,
    meta: EnvironmentMeta,
    chat: ConversationId,
    change: FolderChanged,
) -> Result<(), OpError> {
    store_folder(tx, chat, &change.cwd, change.worktree_id)?;
    let envelope = append(
        tx,
        meta,
        &now(tx)?,
        chat_event(chat, Event::ConversationFolderChanged(change.clone())),
    )?;

    store_divider(tx, chat, envelope.seq, &change)
}

pub fn store_divider(
    conn: &Connection,
    chat: ConversationId,
    seq: Seq,
    change: &FolderChanged,
) -> Result<(), OpError> {
    let block_id = BlockId(format!("folder:{seq}"));

    if block_exists(conn, &block_id)? {
        return Ok(());
    }

    insert_block(
        conn,
        chat,
        BlockRow {
            block_id: block_id.0,
            kind: "notice",
            text: Some(format!(
                "Moved from {} to {}",
                change.previous_cwd, change.cwd
            )),
            ..BlockRow::default()
        },
    )
}
