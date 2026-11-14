use std::sync::Arc;

use markhor_contract::attachment::MAX_FILE_BYTES;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_live_part::PartFile;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::{Pinned, stale_pairing};

const THUMBNAIL_CAP: u64 = 256 * 1024;

impl ChatCtx {
    pub async fn thumbnail_real(self: &Arc<Self>, id: &str) -> Result<Vec<u8>, CoreError> {
        let transport = self.pinned()?;
        let mut bytes = Vec::new();

        self.download(
            &transport,
            &format!("/v1/attachments/{id}/thumbnail"),
            THUMBNAIL_CAP,
            &mut |chunk| {
                bytes.extend_from_slice(chunk);

                Ok(())
            },
        )
        .await?;
        self.require_current(&transport)?;

        Ok(bytes)
    }

    /* part file beside dest; replaced only on success */
    pub async fn file_real(self: &Arc<Self>, id: &str, dest: &str) -> Result<(), CoreError> {
        let transport = self.pinned()?;
        let mut part = PartFile::kept_in(&self.session.options.cache_dir, dest)?;
        let result = self
            .download(
                &transport,
                &format!("/v1/attachments/{id}/content"),
                MAX_FILE_BYTES,
                &mut |chunk| {
                    /* a wipe or new pairing stops the stream */
                    if self.require_current(&transport).is_err() {
                        return Err("pairing changed".to_owned());
                    }

                    part.write(chunk)
                },
            )
            .await;

        result?;
        part.sync()?;
        self.commit_download(&transport, part, dest)
    }

    /* the pairing check and rename share one lock */
    pub(crate) fn commit_download(
        &self,
        transport: &Pinned,
        part: PartFile,
        dest: &str,
    ) -> Result<(), CoreError> {
        let state = self.session.lock();

        if state.pairing_gen != self.epoch {
            return Err(CoreError::Unpaired);
        }

        if state.epoch != transport.epoch {
            return Err(stale_pairing());
        }

        let renamed = part.finish(dest);

        drop(state);

        renamed
    }

    pub(crate) fn require_current(&self, transport: &Pinned) -> Result<(), CoreError> {
        self.fence()?;

        if self.session.is_current(transport) {
            return Ok(());
        }

        Err(stale_pairing())
    }

    pub(crate) async fn download(
        &self,
        transport: &Pinned,
        path: &str,
        cap: u64,
        sink: &mut (dyn FnMut(&[u8]) -> Result<(), String> + Send),
    ) -> Result<(), CoreError> {
        match transport.fetch(path, cap, sink).await {
            Ok(200..=299) => Ok(()),
            Ok(401) => self.settle(
                transport,
                Err(crate::wire::wire_result::Failure::Unauthorized),
            ),
            Ok(status) => Err(CoreError::Rejected {
                status,
                code: "download".to_owned(),
                message: "the file could not be read".to_owned(),
                retry_after_ms: None,
            }),
            Err(reason) => Err(CoreError::Offline { reason }),
        }
    }
}
