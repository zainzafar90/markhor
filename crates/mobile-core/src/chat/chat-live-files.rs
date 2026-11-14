use crate::chat::chat_live_source::{Source, clean_name};
use std::sync::Arc;
use std::time::Duration;

use base64ct::{Base64, Encoding};
use markhor_contract::attachment::{
    AttachmentKind, MAX_FILE_BYTES, MAX_IMAGE_BYTES, NewAttachment, UploadState,
};
use markhor_contract::ids::{AttachmentId, ConversationId};

use crate::cache::cache_outbox::StoredFile;
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_upload_phase::UploadPhase;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Pinned;
use crate::wire::wire_api_chat as api;
use crate::wire::wire_retry::{RetryOutcome, retry_idempotent};

impl ChatCtx {
    pub async fn upload_real(
        self: &Arc<Self>,
        source: Source,
        name: &str,
        mime: &str,
        thumbnail: Option<Vec<u8>>,
        wanted: Option<AttachmentId>,
    ) -> Result<String, CoreError> {
        let transport = self.pinned()?;
        let chat = self.chat_id()?;
        let size = source.size()?;
        let name = clean_name(name);
        let image = mime.starts_with("image/");
        let shown = StoredFile {
            attachment_id: String::new(),
            name: name.clone(),
            mime: mime.to_owned(),
            is_image: image,
            size,
        };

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

        let key = source.resume_key(size, &name, mime);
        let id = match (wanted, &key) {
            (Some(id), _) => id,
            (None, Some(key)) => self.lock().live.resumes.id_for(key),
            (None, None) => AttachmentId::new_v7(),
        };
        let held = StoredFile {
            attachment_id: id.to_string(),
            ..shown.clone()
        };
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
            thumbnail: thumbnail
                .filter(|_| image)
                .map(|bytes| Base64::encode_string(&bytes)),
        };
        self.lock().live.staged.insert(id.to_string(), held);
        self.set_phase(
            &id.to_string(),
            UploadPhase::Uploading {
                sent: 0,
                total: size,
            },
        );

        let sent = self.push(&transport, chat, id, &body, &source).await;

        if let Err(error) = &sent {
            let reason = error.class().to_owned();

            self.set_phase(&id.to_string(), UploadPhase::Failed { reason });
        }

        if let (Err(error), Some(key)) = (&sent, &key)
            && !matches!(error, CoreError::Offline { .. })
        {
            self.lock().live.resumes.forget(key);
        }

        sent?;

        if let Some(key) = &key {
            self.lock().live.resumes.forget(key);
        }

        self.session
            .new_chat
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .note_file(chat, id);

        let key = id.to_string();

        let kept = StoredFile {
            attachment_id: key.clone(),
            ..shown
        };

        self.session
            .new_chat
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .note_meta(chat, kept.clone());
        self.lock().live.staged.insert(key.clone(), kept);
        self.set_phase(&key, UploadPhase::Ready);

        Ok(key)
    }

    /* create answers with the offset already held */
    async fn push(
        self: &Arc<Self>,
        transport: &Pinned,
        chat: ConversationId,
        id: AttachmentId,
        body: &NewAttachment,
        source: &Source,
    ) -> Result<(), CoreError> {
        let created = retry(|| api::create_attachment(transport, chat, body)).await;
        let mut status = self.finish(transport, created)?;

        while status.state == UploadState::Uploading {
            let offset = status.received;
            let bytes = source.chunk(offset)?;

            if bytes.is_empty() {
                return Err(CoreError::invalid("the file changed while uploading"));
            }

            let put = retry(|| api::put_chunk(transport, id, offset, bytes.clone())).await;
            let next = self.finish(transport, put)?;

            if next.received <= offset {
                return Err(CoreError::invalid(
                    "the server stopped accepting the upload",
                ));
            }

            self.report(id, next.received, body.size);
            status = next;
        }

        Ok(())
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

        self.lock().live.staged.remove(&id.to_string());
        self.lock().live.uploads.remove(&id.to_string());
        self.session
            .new_chat
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .drop_meta(&id.to_string());
        self.drop_draft_file(&id.to_string());

        match self.settle(&transport, result) {
            Err(CoreError::Rejected { status: 404, .. }) | Ok(_) => Ok(()),
            Err(error) => Err(error),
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
