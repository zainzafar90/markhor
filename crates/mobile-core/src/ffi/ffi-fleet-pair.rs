use std::sync::Arc;

use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_fleet::MarkhorFleet;
use crate::ffi::ffi_records::{ConnectionState, PairOutcome, PairPreview};

#[uniffi::export]
impl MarkhorFleet {
    /* changes with every pairing saved */
    pub fn pairing_ticket(&self, server_id: String) -> Option<String> {
        self.inner
            .slot(&server_id)
            .filter(|slot| slot.is_paired())
            .and_then(|slot| slot.client.session.saved_pairing())
            .map(|pairing| pairing.credential_id)
    }

    /* none once that pairing is gone or replaced */
    pub fn client_for_ticket(
        &self,
        server_id: String,
        ticket: String,
    ) -> Option<Arc<MarkhorClient>> {
        (self.pairing_ticket(server_id.clone()).as_ref() == Some(&ticket))
            .then(|| self.client(server_id))
            .flatten()
    }

    /* demo only; a paired fleet ignores it */
    pub fn demo_offline(&self, server_id: String) {
        if let Some(slot) = self
            .inner
            .slot(&server_id)
            .filter(|_| self.inner.vaults.is_none())
        {
            slot.client.session.install(None);
            slot.client.session.set_connection(ConnectionState::Offline);
        }
    }

    pub fn pair_preview(&self, link: String) -> Result<PairPreview, CoreError> {
        self.primary()?.pair_preview(link)
    }

    /* adds a server or replaces its saved pairing */
    pub async fn pair_claim(&self, link: String) -> Result<PairOutcome, CoreError> {
        let fleet = self.inner.clone();

        self.primary()?
            .run(async move { fleet.add_server(link).await })
            .await
    }

    pub fn remove(&self, server_id: String) -> Result<(), CoreError> {
        self.inner.remove_server(&server_id)
    }
}
