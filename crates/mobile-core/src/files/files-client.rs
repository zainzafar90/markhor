use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::files::files_view::{FileView, FolderView};

#[uniffi::export]
impl MarkhorClient {
    /* empty folder is the workspace root; read-only */
    pub async fn chat_folder(
        &self,
        conversation_id: String,
        folder: String,
        ticket: Option<String>,
    ) -> Result<FolderView, CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .chat_folder(&conversation_id, &folder, ticket.as_deref())
                .await
        })
        .await
    }

    pub async fn chat_file(
        &self,
        conversation_id: String,
        path: String,
        ticket: Option<String>,
    ) -> Result<FileView, CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .chat_file(&conversation_id, &path, ticket.as_deref())
                .await
        })
        .await
    }
}
