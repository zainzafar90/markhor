use markhor_contract::ids::ConversationId;
use markhor_contract::queue_skip::QueueSkipReason;
use rusqlite::{OptionalExtension, params};

use crate::checkpoint::Checkpoints;
use crate::dispatch::folder_locks::FolderLocks;
use crate::op_error::OpError;
use crate::store::handle::Store;

/* first queued send folder; paused has own reason */
const QUEUED_FOLDER: &str = "SELECT r.cwd FROM command_states q
     JOIN conversations c ON c.conversation_id = q.conversation_id
     JOIN receipts r ON r.command_id = q.command_id
     WHERE q.conversation_id = ?1 AND q.status = 'queued' AND c.queue_paused_reason IS NULL
     ORDER BY q.queue_position LIMIT 1";

/* why queued sends wait, if folder */
pub async fn queue_skip(
    store: &Store,
    folders: &FolderLocks,
    checkpoints: &Checkpoints,
    chat: ConversationId,
) -> Result<Option<QueueSkipReason>, OpError> {
    let folder = store
        .read(move |conn| {
            Ok(conn
                .query_row(QUEUED_FOLDER, params![chat.to_string()], |row| {
                    row.get::<_, String>(0)
                })
                .optional()?)
        })
        .await?;
    let Some(folder) = folder else {
        return Ok(None);
    };

    if checkpoints.repair_blocked(&folder)? {
        return Ok(Some(QueueSkipReason::RestoreBlocked));
    }

    Ok(folders
        .holds(&folder)?
        .then_some(QueueSkipReason::FolderBusy))
}
