use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;

#[uniffi::export]
impl MarkhorClient {
    pub async fn cancel_resume(
        &self,
        task_id: String,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.cancel_resume(&task_id, ticket.as_deref()).await })
            .await
    }
}
