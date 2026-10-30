use markhor_contract::ids::{AttachmentId, TransferId};
use rusqlite::params;

use crate::op_error::OpError;
use crate::server_app::App;
use crate::transfer::files::{FileName, read_at};
use crate::transfer::source_lock::transfer_dir;

/* only a locked chat's own or linked attachments leave, never another chat's */
async fn owns_attachment(
    app: &App,
    transfer: TransferId,
    attachment: AttachmentId,
) -> Result<bool, OpError> {
    app.store
        .read(move |conn| {
            Ok(conn.query_row(
                "SELECT EXISTS (SELECT 1 FROM chat_moves m
                    JOIN attachments a ON a.conversation_id = m.conversation_id
                    WHERE m.transfer_id = ?1 AND m.direction = 'to' AND m.stage = 'moving'
                      AND a.attachment_id = ?2 AND a.state = 'claimed')
                 OR EXISTS (SELECT 1 FROM chat_moves m
                    JOIN attachment_links l ON l.conversation_id = m.conversation_id
                    WHERE m.transfer_id = ?1 AND m.direction = 'to' AND m.stage = 'moving'
                      AND l.attachment_id = ?2 AND l.command_id IS NOT NULL)",
                params![transfer.to_string(), attachment.to_string()],
                |row| row.get(0),
            )?)
        })
        .await
}

pub async fn read_chunk(
    app: &App,
    transfer: TransferId,
    name: FileName,
    offset: u64,
    len: u64,
) -> Result<Vec<u8>, OpError> {
    let path = match name {
        FileName::Patch => transfer_dir(&app.data_dir, transfer).join("patch"),
        FileName::Attachment(id) => {
            if !owns_attachment(app, transfer, id).await? {
                return Err(OpError::not_found("no such attachment in this move"));
            }

            app.uploads.dir.stored(id)
        }
    };

    read_at(path, offset, len).await
}
