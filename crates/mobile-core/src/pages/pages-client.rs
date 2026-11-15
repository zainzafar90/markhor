use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::pages::pages_records::PageLink;

#[uniffi::export]
impl MarkhorClient {
    pub async fn open_page(
        &self,
        conversation_id: String,
        path: String,
        ticket: Option<String>,
    ) -> Result<PageLink, CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .open_page_link(&conversation_id, &path, ticket.as_deref())
                .await
        })
        .await
    }

    /* returns the seconds the link now lasts */
    pub async fn renew_page(
        &self,
        link_id: String,
        ticket: Option<String>,
    ) -> Result<u64, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.renew_page_link(&link_id, ticket.as_deref()).await })
            .await
    }
}
