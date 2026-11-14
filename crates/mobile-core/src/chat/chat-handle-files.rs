use std::sync::Arc;

use crate::chat::chat_demo_misc::demo_upload;
use crate::chat::chat_demo_pictures::attachment_picture;
use crate::chat::chat_handle::ChatHandle;
use crate::chat::chat_live_source::Source;
use crate::ffi::ffi_error::CoreError;

/* a 1x1 PNG stands in for demo thumbnails */
const DEMO_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0x0d, 0x49, 0x48, 0x44, 0x52, 0, 0, 0,
    1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1f, 0x15, 0xc4, 0x89, 0, 0, 0, 0x0d, 0x49, 0x44, 0x41, 0x54,
    0x78, 0x9c, 0x63, 0xf8, 0xff, 0xff, 0x3f, 0, 5, 0xfe, 2, 0xfe, 0xa7, 0x35, 0x81, 0x84, 0, 0, 0,
    0, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

#[uniffi::export]
impl ChatHandle {
    pub async fn upload_attachment_bytes(
        &self,
        bytes: Vec<u8>,
        name: String,
        mime: String,
        thumbnail: Option<Vec<u8>>,
    ) -> Result<String, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return demo_upload(bytes.len() as u64, &name, &mime);
            }

            ctx.upload_real(Source::Bytes(bytes), &name, &mime, thumbnail)
                .await
        })
        .await
    }

    pub async fn upload_attachment_file(
        &self,
        file_path: String,
        name: String,
        mime: String,
        thumbnail: Option<Vec<u8>>,
    ) -> Result<String, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if !ctx.session.demo {
                return ctx
                    .upload_real(Source::File(file_path.into()), &name, &mime, thumbnail)
                    .await;
            }

            let size = std::fs::metadata(&file_path)
                .map_err(|_| CoreError::invalid("the file could not be read"))?
                .len();

            demo_upload(size, &name, &mime)
        })
        .await
    }

    pub async fn remove_attachment(&self, attachment_id: String) -> Result<(), CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            let _ = &attachment_id;

            if ctx.session.demo {
                return Ok(());
            }

            ctx.remove_attachment_real(&attachment_id).await
        })
        .await
    }

    /* thumbnails only: small enough to hold in memory */
    pub async fn attachment_bytes(
        &self,
        attachment_id: String,
        thumbnail: bool,
    ) -> Result<Vec<u8>, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            let _ = &attachment_id;

            if !thumbnail {
                return Err(CoreError::invalid("use attachment_to_file for full files"));
            }

            if ctx.session.demo {
                return Ok(attachment_picture(&attachment_id)
                    .unwrap_or(DEMO_PNG)
                    .to_vec());
            }

            ctx.thumbnail_real(&attachment_id).await
        })
        .await
    }

    /* the caller owns dest_path */
    pub async fn attachment_to_file(
        &self,
        attachment_id: String,
        dest_path: String,
    ) -> Result<(), CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            let _ = &attachment_id;

            if !ctx.session.demo {
                return ctx.file_real(&attachment_id, &dest_path).await;
            }

            let bytes = attachment_picture(&attachment_id).unwrap_or(b"demo attachment\n");

            std::fs::write(&dest_path, bytes)
                .map_err(|_| CoreError::invalid("the file could not be written"))
        })
        .await
    }
}
