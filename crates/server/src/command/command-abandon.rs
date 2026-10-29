use rusqlite::{Transaction, params};
use zenro_contract::ids::{CommandId, ConversationId};
use zenro_contract::write::AbandonReply;

use crate::command::receipt::find_receipt;
use crate::command::status::command_status;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::store::handle::Store;

pub fn is_abandoned(tx: &Transaction<'_>, command_id: CommandId) -> Result<bool, OpError> {
    let found: i64 = tx.query_row(
        "SELECT COUNT(*) FROM abandoned_commands WHERE command_id = ?1",
        params![command_id.to_string()],
        |row| row.get(0),
    )?;

    Ok(found == 1)
}

/* one writer orders this against accept, so exactly one wins */
pub fn abandon_in(
    tx: &Transaction<'_>,
    conversation_id: ConversationId,
    command_id: CommandId,
) -> Result<AbandonReply, OpError> {
    if let Some(receipt) = find_receipt(tx, command_id)? {
        let status = command_status(tx, receipt.command_id)?;

        return Ok(AbandonReply::Exists { status });
    }

    let at = now(tx)?;

    tx.execute(
        "INSERT OR IGNORE INTO abandoned_commands (command_id, conversation_id, abandoned_at)
         VALUES (?1, ?2, ?3)",
        params![command_id.to_string(), conversation_id.to_string(), at],
    )?;

    Ok(AbandonReply::Abandoned)
}

pub async fn abandon_command(
    store: &Store,
    conversation_id: ConversationId,
    command_id: CommandId,
) -> Result<AbandonReply, OpError> {
    store
        .write(move |tx| abandon_in(tx, conversation_id, command_id))
        .await
}
