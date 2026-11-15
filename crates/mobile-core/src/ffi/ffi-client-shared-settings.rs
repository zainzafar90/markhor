use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_shared_settings::{IdleMode, ShelfServerSetting};
use crate::ffi::ffi_records_shelf::ShelfRule;

/* settings the server keeps for every paired device */
#[uniffi::export]
impl MarkhorClient {
    pub async fn shelf_setting(
        &self,
        ticket: Option<String>,
    ) -> Result<ShelfServerSetting, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.shelf_setting(ticket.as_deref()).await })
            .await
    }

    pub async fn set_shelf_setting(
        &self,
        rule: ShelfRule,
        ticket: Option<String>,
    ) -> Result<ShelfServerSetting, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.set_shelf_setting(rule, ticket.as_deref()).await })
            .await
    }

    pub async fn idle_mode(&self, ticket: Option<String>) -> Result<IdleMode, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.idle_mode(ticket.as_deref()).await })
            .await
    }

    pub async fn set_idle_mode(
        &self,
        mode: IdleMode,
        ticket: Option<String>,
    ) -> Result<IdleMode, CoreError> {
        let session = self.session.clone();

        self.run(async move { session.set_idle_mode(mode, ticket.as_deref()).await })
            .await
    }

    pub async fn set_keep_on_deck(
        &self,
        conversation_id: String,
        keep: bool,
        ticket: Option<String>,
    ) -> Result<(), CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .set_keep_on_deck(&conversation_id, keep, ticket.as_deref())
                .await
        })
        .await
    }

    /* returns the ids this server knows, safe to forget locally */
    pub async fn migrate_kept_chats(
        &self,
        conversation_ids: Vec<String>,
        ticket: Option<String>,
    ) -> Result<Vec<String>, CoreError> {
        let session = self.session.clone();

        self.run(async move {
            session
                .migrate_kept(conversation_ids, ticket.as_deref())
                .await
        })
        .await
    }
}
