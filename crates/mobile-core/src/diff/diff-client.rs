use crate::diff::diff_view::DiffView;
use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;

#[uniffi::export]
impl MarkhorClient {
    /* working tree against its base; read-only */
    pub async fn chat_diff(
        &self,
        conversation_id: String,
        ticket: Option<String>,
    ) -> Result<DiffView, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.chat_diff(&conversation_id, ticket.as_deref()).await })
            .await
    }
}
