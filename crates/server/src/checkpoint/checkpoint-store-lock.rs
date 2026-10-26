use std::sync::Arc;

use tokio::sync::RwLock;

use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::store::ProjectStore;
use crate::sync::poison_lock::lock;

impl Checkpoints {
    pub(super) fn store_lock(&self, store: &ProjectStore) -> Arc<RwLock<()>> {
        let mut stores = lock(&self.inner.stores);

        stores.entry(store.dir().to_owned()).or_default().clone()
    }
}
