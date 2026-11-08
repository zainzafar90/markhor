use markhor_contract::attachment::{AttachmentStatus, UploadState};
use markhor_contract::ids::{AttachmentId, ConversationId};
use rusqlite::{Connection, params};

use crate::attachment::files::blocking;
use crate::attachment::upload::Uploads;
use crate::journal::append::now;
use crate::op_error::OpError;

impl Uploads {
    /* copy is claimable in the asking chat */
    pub async fn copy(
        &self,
        source: AttachmentId,
        destination: Option<ConversationId>,
    ) -> Result<AttachmentStatus, OpError> {
        let row = self.row(source).await?;

        if row.state == UploadState::Uploading {
            return Err(OpError::invalid(format!(
                "{} is still uploading",
                row.reference.name
            )));
        }

        let copy = AttachmentId::new_v7();
        let dir = self.dir.clone();

        blocking(move || std::fs::hard_link(dir.stored(source), dir.stored(copy))).await?;

        let inserted = self
            .store
            .write(move |tx| insert_copy(tx, source, copy, destination))
            .await;

        if let Err(error) = inserted {
            let dir = self.dir.clone();

            blocking(move || dir.remove(copy)).await?;

            return Err(error);
        }

        self.status(copy).await
    }
}

pub(in crate::attachment) fn insert_copy(
    conn: &Connection,
    source: AttachmentId,
    copy: AttachmentId,
    destination: Option<ConversationId>,
) -> Result<(), OpError> {
    let at = now(conn)?;
    let inserted = conn.execute(
        "INSERT INTO attachments (attachment_id, conversation_id, name, mime, kind, size, width,
             height, thumbnail, received, state, created_at, updated_at)
         SELECT ?2, COALESCE(?4, conversation_id), name, mime, kind, size, width, height,
             thumbnail, size, 'ready', ?3, ?3 FROM attachments a
         WHERE attachment_id = ?1 AND state <> 'uploading'
             AND (?4 IS NULL OR conversation_id = ?4 OR EXISTS (
                 SELECT 1 FROM attachment_links
                 WHERE attachment_id = a.attachment_id AND conversation_id = ?4))",
        params![
            source.to_string(),
            copy.to_string(),
            at,
            destination.map(|chat| chat.to_string())
        ],
    )?;

    match inserted {
        1 => Ok(()),
        _ => Err(OpError::not_found("attachment not found")),
    }
}

#[cfg(test)]
#[path = "attachment-copy-tests.rs"]
mod tests;
