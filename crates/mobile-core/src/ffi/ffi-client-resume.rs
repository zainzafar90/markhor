use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_resume::ResumeState;

#[uniffi::export]
impl MarkhorClient {
    pub async fn resume_state(
        &self,
        conversation_id: String,
        ticket: Option<String>,
    ) -> Result<ResumeState, CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .resume_state(&conversation_id, ticket.as_deref())
                .await
        })
        .await
    }

    pub async fn set_auto_resume(
        &self,
        conversation_id: String,
        on: bool,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .set_auto_resume(&conversation_id, on, ticket.as_deref())
                .await
        })
        .await
    }
}
