use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_newchat::ProjectOption;

#[uniffi::export]
impl MarkhorClient {
    pub async fn create_project(&self, name: String) -> Result<ProjectOption, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.create_project(name).await })
            .await
    }

    pub async fn clone_project(
        &self,
        url: String,
        name: String,
        parent: String,
    ) -> Result<ProjectOption, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.clone_project(url, name, parent).await })
            .await
    }

    /* silent for the waiting clone; Err only if the server cannot be told */
    pub async fn cancel_clone(&self) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move { session.cancel_clone().await }).await
    }

    /* git's latest phase of the running clone; empty if none */
    pub fn clone_progress(&self) -> String {
        self.session.clone_progress()
    }
}
