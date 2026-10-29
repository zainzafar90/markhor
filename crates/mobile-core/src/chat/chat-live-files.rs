use crate::chat::chat_live_source::{Source, clean_name};
use std::io::Write;
use std::sync::Arc;
use std::time::Duration;

use zenro_contract::attachment::{
    AttachmentKind, MAX_FILE_BYTES, MAX_IMAGE_BYTES, NewAttachment, UploadState,
};
use zenro_contract::ids::AttachmentId;

use crate::chat::chat_ctx::ChatCtx;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Pinned;
use crate::wire::wire_api_chat as api;
use crate::wire::wire_retry::{RetryOutcome, retry_idempotent};

const THUMBNAIL_CAP: u64 = 256 * 1024;

impl ChatCtx {
    pub async fn upload_real(
        self: &Arc<Self>,
        source: Source,
        name: &str,
        mime: &str,
    ) -> Result<String, CoreError> {
        let transport = self.pinned()?;
        let chat = self.chat_id()?;
        let size = source.size()?;
        let name = clean_name(name);
        let image = mime.starts_with("image/");

        if name.is_empty()
            || size == 0
            || size
                > if image {
                    MAX_IMAGE_BYTES
                } else {
                    MAX_FILE_BYTES
                }
        {
            return Err(CoreError::invalid(
                "the file is empty, too large or unnamed",
            ));
        }

        let id = AttachmentId::new_v7();
        let body = NewAttachment {
            attachment_id: id,
            name,
            mime: mime.to_owned(),
            kind: if image {
                AttachmentKind::Image
            } else {
                AttachmentKind::File
            },
            size,
            width: None,
            height: None,
            thumbnail: None,
        };
        let created = retry(|| api::create_attachment(&transport, chat, &body)).await;
        let mut status = self.finish(&transport, created)?;

        while status.state == UploadState::Uploading {
            let offset = status.received;
            let bytes = source.chunk(offset)?;

            if bytes.is_empty() {
                return Err(CoreError::invalid("the file changed while uploading"));
            }

            let put = retry(|| api::put_chunk(&transport, id, offset, bytes.clone())).await;
            let next = self.finish(&transport, put)?;

            if next.received <= offset {
                return Err(CoreError::invalid(
                    "the server stopped accepting the upload",
                ));
            }

            status = next;
        }

        Ok(id.to_string())
    }

    fn finish<T>(&self, transport: &Pinned, outcome: RetryOutcome<T>) -> Result<T, CoreError> {
        use crate::wire::wire_result::Failure;

        match outcome {
            RetryOutcome::Ok(value) => Ok(value),
            RetryOutcome::Unauthorized => self.settle(transport, Err(Failure::Unauthorized)),
            RetryOutcome::Failed(failure) | RetryOutcome::Exhausted(failure) => {
                self.settle(transport, Err(failure))
            }
        }
    }

    pub async fn remove_attachment_real(self: &Arc<Self>, id: &str) -> Result<(), CoreError> {
        let transport = self.pinned()?;
        let id = uuid::Uuid::parse_str(id)
            .map(AttachmentId)
            .map_err(|_| CoreError::invalid("not an attachment id"))?;
        let result = api::remove_attachment(&transport, id).await;

        match self.settle(&transport, result) {
            Err(CoreError::Rejected { status: 404, .. }) | Ok(_) => Ok(()),
            Err(error) => Err(error),
        }
    }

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

        Ok(bytes)
    }

    /* a full file streams to disk; a partial file is removed on failure */
    pub async fn file_real(self: &Arc<Self>, id: &str, dest: &str) -> Result<(), CoreError> {
        let transport = self.pinned()?;

        if dest.is_empty() {
            return Err(CoreError::invalid("no destination"));
        }

        let mut file = std::fs::File::create(dest)
            .map_err(|_| CoreError::invalid("the file could not be written"))?;
        let result = self
            .download(
                &transport,
                &format!("/v1/attachments/{id}/content"),
                MAX_FILE_BYTES,
                &mut |chunk| file.write_all(chunk).map_err(|_| "write failed".to_owned()),
            )
            .await;

        if result.is_err() {
            drop(file);
            let _ = std::fs::remove_file(dest);
        }

        result
    }

    async fn download(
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

async fn retry<T, F, Fut>(send: F) -> RetryOutcome<T>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = crate::wire::wire_result::ApiResult<T>>,
{
    retry_idempotent(send, |ms| tokio::time::sleep(Duration::from_millis(ms))).await
}
