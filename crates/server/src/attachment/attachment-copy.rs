use markhor_contract::attachment::{AttachmentStatus, UploadState};
use markhor_contract::ids::AttachmentId;
use rusqlite::{Connection, params};

use crate::attachment::files::blocking;
use crate::attachment::upload::Uploads;
use crate::journal::append::now;
use crate::op_error::OpError;

impl Uploads {
    /* resend needs files that can be claimed again; bytes stay once */
    pub async fn copy(&self, source: AttachmentId) -> Result<AttachmentStatus, OpError> {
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
            .write(move |tx| insert_copy(tx, source, copy))
            .await;

        if let Err(error) = inserted {
            let dir = self.dir.clone();

            blocking(move || dir.remove(copy)).await?;

            return Err(error);
        }

        self.status(copy).await
    }
}

fn insert_copy(conn: &Connection, source: AttachmentId, copy: AttachmentId) -> Result<(), OpError> {
    let at = now(conn)?;
    let inserted = conn.execute(
        "INSERT INTO attachments (attachment_id, conversation_id, name, mime, kind, size, width,
             height, thumbnail, received, state, created_at, updated_at)
         SELECT ?2, conversation_id, name, mime, kind, size, width, height, thumbnail, size,
             'ready', ?3, ?3 FROM attachments WHERE attachment_id = ?1 AND state <> 'uploading'",
        params![source.to_string(), copy.to_string(), at],
    )?;

    match inserted {
        1 => Ok(()),
        _ => Err(OpError::not_found("attachment not found")),
    }
}
