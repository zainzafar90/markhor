use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::pullrequest::pullrequest_detail_records::PullRequestDetail;

#[uniffi::export]
impl MarkhorClient {
    pub async fn pull_request_detail(
        &self,
        project_id: String,
        number: u64,
        ticket: Option<String>,
    ) -> Result<PullRequestDetail, CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .pull_request_detail(&project_id, number, ticket.as_deref())
                .await
        })
        .await
    }
}
