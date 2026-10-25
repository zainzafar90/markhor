use std::sync::Arc;

use tokio::sync::RwLock;

use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::store::ProjectStore;

impl Checkpoints {
    pub(super) fn store_lock(&self, store: &ProjectStore) -> Arc<RwLock<()>> {
        let mut stores = match self.inner.stores.lock() {
            Ok(stores) => stores,
            Err(poisoned) => poisoned.into_inner(),
        };

        stores.entry(store.dir().to_owned()).or_default().clone()
    }
}
