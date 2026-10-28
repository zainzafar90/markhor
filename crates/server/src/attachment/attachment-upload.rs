use zenro_contract::attachment::{AttachmentKind, AttachmentStatus, NewAttachment, UploadState};
use zenro_contract::ids::{AttachmentId, ConversationId};

use crate::attachment::budget::UploadBudget;
use crate::attachment::files::{AttachmentDir, blocking};
use crate::attachment::input::{same_file, validate_new};
use crate::attachment::row::{AttachmentRow, advance, insert_new, load, mark_ready};
use crate::attachment::sniff::sniff_image;
use crate::command::target::load_conversation;
use crate::op_error::OpError;
use crate::store::handle::Store;

#[derive(Clone)]
pub struct Uploads {
    pub store: Store,
    pub dir: AttachmentDir,
    pub budget: UploadBudget,
}

impl Uploads {
    pub fn new(store: Store, dir: AttachmentDir) -> Self {
        Self {
            store,
            dir,
            budget: UploadBudget::new(),
        }
    }

    /* same id and same file: the first answer again */
    pub async fn create(
        &self,
        conversation_id: ConversationId,
        body: NewAttachment,
    ) -> Result<AttachmentStatus, OpError> {
        let thumbnail = validate_new(&body)?;
        let row = self
            .store
            .write(move |tx| {
                load_conversation(tx, conversation_id)?;

                if let Some(row) = load(tx, body.attachment_id)? {
                    return same_file(row, conversation_id, &body);
                }

                insert_new(tx, conversation_id, &body, thumbnail)?;

                required(load(tx, body.attachment_id)?)
            })
            .await?;

        Ok(self.status_of(row))
    }

    pub async fn status(&self, id: AttachmentId) -> Result<AttachmentStatus, OpError> {
        let uploads = self.clone();

        self.dir
            .serialized(id, async move { uploads.status_locked(id).await })
            .await
    }

    async fn status_locked(&self, id: AttachmentId) -> Result<AttachmentStatus, OpError> {
        let row = self.row(id).await?;
        let row = self.settle(row).await?;

        Ok(self.status_of(row))
    }

    /* offset must be where the server stopped */
    pub async fn put_chunk(
        &self,
        id: AttachmentId,
        offset: u64,
        bytes: Vec<u8>,
    ) -> Result<AttachmentStatus, OpError> {
        let uploads = self.clone();

        self.dir
            .serialized(id, async move {
                uploads.put_chunk_locked(id, offset, bytes).await
            })
            .await
    }

    async fn put_chunk_locked(
        &self,
        id: AttachmentId,
        offset: u64,
        bytes: Vec<u8>,
    ) -> Result<AttachmentStatus, OpError> {
        let row = self.row(id).await?;
        let size = row.reference.size;
        let end = offset.saturating_add(bytes.len() as u64);

        if bytes.is_empty() || end > size {
            return Err(OpError::invalid(format!(
                "chunk {offset}..{end} does not fit a {size}-byte upload"
            )));
        }

        if row.state != UploadState::Uploading || end <= row.received {
            return self.status_locked(id).await;
        }

        if offset != row.received {
            return Err(OpError::invalid(format!(
                "upload resumes at byte {}; nothing was stored",
                row.received
            )));
        }

        let dir = self.dir.clone();

        blocking(move || dir.write_at(id, offset, &bytes)).await?;
        let advanced = self
            .store
            .write(move |tx| advance(tx, id, offset, end))
            .await?;

        if !advanced {
            return Err(OpError::Persistence(
                "upload offset changed while writing".to_owned(),
            ));
        }

        self.status_locked(id).await
    }

    async fn row(&self, id: AttachmentId) -> Result<AttachmentRow, OpError> {
        let row = self.store.read(move |conn| load(conn, id)).await?;

        required(row)
    }

    /* all bytes in: sniff, move into place, mark ready */
    async fn settle(&self, row: AttachmentRow) -> Result<AttachmentRow, OpError> {
        let complete = row.received == row.reference.size;

        if row.state != UploadState::Uploading || !complete {
            return Ok(row);
        }

        let id = row.reference.attachment_id;
        let dir = self.dir.clone();
        let head = blocking(move || dir.head(id)).await?;
        let mime = match (row.reference.kind, sniff_image(&head)) {
            (AttachmentKind::File, _) => row.reference.mime.clone(),
            (AttachmentKind::Image, Some(mime)) => mime.to_owned(),
            (AttachmentKind::Image, None) => {
                self.discard_locked(id).await?;

                return Err(OpError::invalid(format!(
                    "{} is not a PNG, JPEG, GIF or WebP image; the upload was removed",
                    row.reference.name
                )));
            }
        };
        let dir = self.dir.clone();

        blocking(move || dir.finish(id, row.reference.size)).await?;
        self.store
            .write(move |tx| mark_ready(tx, id, &mime))
            .await?;

        self.row(id).await
    }

    pub async fn discard(&self, id: AttachmentId) -> Result<bool, OpError> {
        let uploads = self.clone();

        self.dir
            .serialized(id, async move { uploads.discard_locked(id).await })
            .await
    }

    async fn discard_locked(&self, id: AttachmentId) -> Result<bool, OpError> {
        let removed = self
            .store
            .write(move |tx| crate::attachment::row::delete_unclaimed(tx, id))
            .await?;
        let dir = self.dir.clone();

        if removed {
            blocking(move || dir.remove(id)).await?;
        }

        Ok(removed)
    }

    pub fn status_of(&self, row: AttachmentRow) -> AttachmentStatus {
        AttachmentStatus {
            environment_id: self.store.meta().environment_id,
            attachment: row.reference,
            received: row.received,
            state: row.state,
        }
    }
}

fn required(row: Option<AttachmentRow>) -> Result<AttachmentRow, OpError> {
    row.ok_or_else(|| OpError::not_found("attachment not found"))
}
