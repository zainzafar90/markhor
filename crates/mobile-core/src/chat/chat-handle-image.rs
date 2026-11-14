use std::sync::Arc;

use crate::chat::chat_demo_pictures::project_picture;
use crate::chat::chat_handle::ChatHandle;
use crate::ffi::ffi_error::CoreError;

const DEMO_SHOT: &[u8] = include_bytes!("../files/files-demo-shot.png");

#[uniffi::export]
impl ChatHandle {
    /* project file under chat folder; 8 MiB */
    pub async fn project_image_bytes(&self, path: String) -> Result<Vec<u8>, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo && path.ends_with("-gone.png") {
                return Err(CoreError::invalid("the file could not be read"));
            }

            if ctx.session.demo {
                return Ok(project_picture(&path, DEMO_SHOT).to_vec());
            }

            ctx.project_image_real(&path).await
        })
        .await
    }
}
