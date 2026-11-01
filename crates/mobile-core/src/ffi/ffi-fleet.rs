use std::sync::Arc;

use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::{ClientConfig, ConnectionState, PairPreview, ServerSummary};
use crate::ffi::ffi_records_inbox::{AttentionAlert, InboxSnapshot};
use crate::ffi::ffi_records_newchat::ServerProjects;
use crate::ffi::ffi_records_usage::UsageIsland;
use crate::ffi::ffi_traits::{ClientListener, VaultFactory};
use crate::fleet::fleet_background::{CHECK_LIMIT, REFRESH_LIMIT, check_all, refresh_all};
use crate::fleet::fleet_core::Fleet;
use crate::fleet::fleet_projects::PROJECTS_LIMIT;
use crate::fleet::fleet_slot::PRIMARY;

#[derive(uniffi::Object)]
pub struct MarkhorFleet {
    pub(crate) inner: Arc<Fleet>,
}

#[uniffi::export]
impl MarkhorFleet {
    #[uniffi::constructor]
    pub fn new(
        config: ClientConfig,
        vaults: Arc<dyn VaultFactory>,
        listener: Arc<dyn ClientListener>,
    ) -> Result<Arc<Self>, CoreError> {
        Ok(Arc::new(Self {
            inner: Fleet::open(config, vaults, listener)?,
        }))
    }

    /* one or two demo servers */
    #[uniffi::constructor]
    pub fn demo(listener: Arc<dyn ClientListener>, servers: u32) -> Result<Arc<Self>, CoreError> {
        Ok(Arc::new(Self {
            inner: Fleet::demo(listener, servers)?,
        }))
    }

    pub fn servers(&self) -> Vec<ServerSummary> {
        self.inner.servers()
    }

    pub fn client(&self, server_id: String) -> Option<Arc<MarkhorClient>> {
        self.inner
            .slot(&server_id)
            .filter(|slot| slot.is_paired())
            .map(|slot| slot.client.clone())
    }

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

    pub fn resume(&self) {
        self.each(MarkhorClient::resume);
    }

    pub fn suspend(&self) {
        self.each(MarkhorClient::suspend);
    }

    pub fn network_changed(&self) {
        self.each(MarkhorClient::network_changed);
    }

    pub fn note_input(&self) {
        self.each(MarkhorClient::note_input);
    }

    pub fn inbox_snapshot(&self) -> InboxSnapshot {
        self.inner.inbox()
    }

    pub fn usage_island(&self) -> Option<UsageIsland> {
        self.inner.usage()
    }

    pub fn connection_state(&self) -> ConnectionState {
        self.inner.connection()
    }

    pub fn dismiss_away(&self) {
        self.each(MarkhorClient::dismiss_away);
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
    pub async fn pair_claim(&self, link: String) -> Result<String, CoreError> {
        let fleet = self.inner.clone();

        self.primary()?
            .run(async move { fleet.add_server(link).await })
            .await
    }

    pub fn remove(&self, server_id: String) -> Result<(), CoreError> {
        self.inner.remove_server(&server_id)
    }

    pub async fn projects(&self) -> Vec<ServerProjects> {
        let fleet = self.inner.clone();
        let Ok(primary) = self.primary() else {
            return Vec::new();
        };

        primary
            .run(async move { Ok(fleet.projects(PROJECTS_LIMIT).await) })
            .await
            .unwrap_or_default()
    }

    /* no stream, no cache paint */
    pub async fn background_check(&self) -> Result<Vec<AttentionAlert>, CoreError> {
        let paired = self.inner.paired();

        self.primary()?
            .run(async move { check_all(CHECK_LIMIT, &paired).await })
            .await
    }

    pub fn server_for_pairing(&self, pairing_id: String) -> Option<String> {
        self.inner
            .server_for_pairing(&pairing_id)
            .map(|slot| slot.id.clone())
    }

    /* false: the pairing changed meanwhile */
    pub fn confirm_told(&self, pairing_id: String, keys: Vec<String>) -> bool {
        self.inner
            .server_for_pairing(&pairing_id)
            .is_some_and(|slot| slot.client.confirm_told(pairing_id, keys))
    }

    /* fails only when no server answered */
    pub async fn refresh(&self) -> Result<(), CoreError> {
        let paired = self.inner.paired();
        let targets = match paired.is_empty() {
            true => self.inner.all(),
            false => paired,
        };

        self.primary()?
            .run(async move { refresh_all(REFRESH_LIMIT, &targets).await })
            .await
    }
}

impl MarkhorFleet {
    fn primary(&self) -> Result<Arc<MarkhorClient>, CoreError> {
        self.inner
            .slot(PRIMARY)
            .map(|slot| slot.client.clone())
            .ok_or_else(|| CoreError::internal("the first server slot is missing"))
    }

    fn each(&self, call: impl Fn(&MarkhorClient)) {
        self.inner.all().iter().for_each(|slot| call(&slot.client));
    }
}
