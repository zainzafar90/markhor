use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::pullrequest::pullrequest_records::PullRequestList;

#[uniffi::export]
impl MarkhorClient {
    pub async fn pull_requests(
        &self,
        project_id: String,
        cursor: Option<String>,
        ticket: Option<String>,
    ) -> Result<PullRequestList, CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .pull_requests(&project_id, cursor, ticket.as_deref())
                .await
        })
        .await
    }
}
