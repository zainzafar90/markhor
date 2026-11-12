use markhor_contract::ids::ConversationId;
use markhor_contract::transfer_manifest::MovedBlock;
use rusqlite::{Connection, params};

use crate::find::hidden_store::fill_chat_marks;
use crate::op_error::OpError;
use crate::transfer::ids::moved_block_id;

/* blocks keep no command, run or blob */
pub fn insert_moved_blocks(
    conn: &Connection,
    chat: ConversationId,
    first: u64,
    blocks: &[MovedBlock],
) -> Result<(), OpError> {
    let chat_id = chat.to_string();
    let start: i64 = conn.query_row(
        "SELECT next_ordinal FROM conversations WHERE conversation_id = ?1",
        params![chat_id],
        |row| row.get(0),
    )?;
    let mut statement = conn.prepare_cached(
        "INSERT INTO blocks (conversation_id, ordinal, block_id, kind, text, tool_id, name,
             input_preview, is_error, output_preview, run_status, error, end_reason, attachments)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
    )?;

    for (offset, block) in blocks.iter().enumerate() {
        let attachments = block
            .attachments
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?;

        statement.execute(params![
            chat_id,
            start + offset as i64,
            moved_block_id(chat, first + offset as u64),
            block.kind,
            block.text,
            block.tool_id,
            block.name,
            block.input_preview,
            block.is_error,
            block.output_preview,
            block.run_status,
            block.error,
            block.end_reason,
            attachments,
        ])?;
    }

    conn.prepare_cached(
        "UPDATE conversations SET next_ordinal = next_ordinal + ?2 WHERE conversation_id = ?1",
    )?
    .execute(params![chat_id, blocks.len() as i64])?;

    fill_chat_marks(conn, &chat_id)
}
