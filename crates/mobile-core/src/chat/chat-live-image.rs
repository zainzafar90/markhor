use std::sync::Arc;

use base64ct::{Base64, Encoding};
use markhor_contract::file_image::{FileImage, IMAGE_READ_CAP_BYTES};

use crate::chat::chat_ctx::ChatCtx;
use crate::ffi::ffi_error::CoreError;
use crate::files::files_path::file_path;
use crate::session::session_ids::conversation_id;
use crate::wire::wire_routes::{chat_path, query_string};

/* the JSON body is base64 of an image at the cap */
pub const BODY_CAP: u64 = IMAGE_READ_CAP_BYTES / 3 * 4 + 4096;

/* over the cap is refused, never cut */
pub fn decode_image(body: &[u8]) -> Result<Vec<u8>, CoreError> {
    let image: FileImage = serde_json::from_slice(body)
        .map_err(|_| CoreError::invalid("the image reply was not readable"))?;
    let bytes = Base64::decode_vec(&image.data)
        .map_err(|_| CoreError::invalid("the image reply was not readable"))?;

    if bytes.len() as u64 > IMAGE_READ_CAP_BYTES {
        return Err(CoreError::invalid("the image is too large"));
    }

    Ok(bytes)
}

impl ChatCtx {
    /* a file under the chat folder, read by the server's image route */
    pub async fn project_image_real(self: &Arc<Self>, path: &str) -> Result<Vec<u8>, CoreError> {
        let path = file_path(path)?;
        let route = chat_path(conversation_id(&self.id)?, "image");
        let query = query_string(&[("path", Some(path))]);
        let transport = self.pinned()?;
        let mut body = Vec::new();

        self.download(
            &transport,
            &format!("{route}{query}"),
            BODY_CAP,
            &mut |chunk| {
                body.extend_from_slice(chunk);

                Ok(())
            },
        )
        .await?;
        self.require_current(&transport)?;

        decode_image(&body)
    }
}
