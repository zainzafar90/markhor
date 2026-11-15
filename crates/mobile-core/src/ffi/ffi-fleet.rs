use std::sync::Arc;

use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::{ClientConfig, ConnectionState, ServerSummary};
use crate::ffi::ffi_records_inbox::{AttentionAlert, InboxSnapshot};
use crate::ffi::ffi_records_newchat::ServerProjects;
use crate::ffi::ffi_records_shelf::ShelfRule;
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

    pub fn prune_empty_slots(&self) {
        self.inner.prune_empty_slots();
    }

    pub fn unreadable_server_count(&self) -> u32 {
        u32::try_from(self.inner.unreadable_slots().len()).unwrap_or(u32::MAX)
    }

    /* drops unsent data; user confirms first */
    pub fn clear_unreadable_servers(&self) -> Result<u32, CoreError> {
        let cleared = self.inner.clear_unreadable()?;

        Ok(u32::try_from(cleared).unwrap_or(u32::MAX))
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

    pub fn set_shelf_rule(&self, rule: ShelfRule) {
        self.inner.set_shelf_rule(rule);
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

    /* one server's alerts need not wait for another */
    pub async fn background_check_server(
        &self,
        server_id: String,
    ) -> Result<Vec<AttentionAlert>, CoreError> {
        let slot = self
            .inner
            .slot(&server_id)
            .filter(|slot| slot.is_paired())
            .ok_or(CoreError::Unpaired)?;
        let client = slot.client.clone();

        client
            .run(async move { check_all(CHECK_LIMIT, &[slot]).await })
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
    pub(crate) fn primary(&self) -> Result<Arc<MarkhorClient>, CoreError> {
        self.inner
            .slot(PRIMARY)
            .map(|slot| slot.client.clone())
            .ok_or_else(|| CoreError::internal("the first server slot is missing"))
    }

    fn each(&self, call: impl Fn(&MarkhorClient)) {
        self.inner.all().iter().for_each(|slot| call(&slot.client));
    }
}
