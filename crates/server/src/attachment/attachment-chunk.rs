use markhor_contract::attachment::{AttachmentStatus, UploadState};
use markhor_contract::ids::AttachmentId;

use crate::attachment::budget::Reserved;
use crate::attachment::files::blocking;
use crate::attachment::row::advance;
use crate::attachment::upload::Uploads;
use crate::op_error::OpError;

impl Uploads {
    /* offset must be where the server stopped */
    pub async fn put_chunk(
        &self,
        id: AttachmentId,
        offset: u64,
        bytes: Vec<u8>,
        hold: Reserved,
    ) -> Result<AttachmentStatus, OpError> {
        let uploads = self.clone();

        self.dir
            .serialized(id, async move {
                uploads.put_chunk_locked(id, offset, bytes, hold).await
            })
            .await
    }

    /* the hold lives in the detached task for as long as the bytes do */
    async fn put_chunk_locked(
        &self,
        id: AttachmentId,
        offset: u64,
        bytes: Vec<u8>,
        _hold: Reserved,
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
}

#[cfg(test)]
#[path = "attachment-chunk-tests.rs"]
mod tests;
