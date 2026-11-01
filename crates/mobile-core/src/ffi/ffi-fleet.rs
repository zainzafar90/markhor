use std::sync::Arc;

use futures::future::join_all;

use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records::{ClientConfig, ServerSummary};
use crate::ffi::ffi_traits::{ClientListener, VaultFactory};
use crate::fleet::fleet_core::Fleet;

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

    pub fn servers(&self) -> Vec<ServerSummary> {
        self.inner.servers()
    }

    pub fn client(&self, server_id: String) -> Option<Arc<MarkhorClient>> {
        self.inner.slot(&server_id).map(|slot| slot.client.clone())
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

    /* fails only when no server answered */
    pub async fn refresh(&self) -> Result<(), CoreError> {
        let paired = self.inner.paired();
        let targets = match paired.is_empty() {
            true => self.inner.all(),
            false => paired,
        };
        let calls = targets.iter().map(|slot| slot.client.refresh());
        let results = join_all(calls).await;

        match results.iter().any(Result::is_ok) {
            true => Ok(()),
            false => results.into_iter().next().unwrap_or(Ok(())),
        }
    }
}

impl MarkhorFleet {
    fn each(&self, call: impl Fn(&MarkhorClient)) {
        self.inner.all().iter().for_each(|slot| call(&slot.client));
    }
}
