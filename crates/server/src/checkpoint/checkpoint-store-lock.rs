use std::sync::Arc;

use tokio::sync::{OwnedRwLockReadGuard, RwLock};

use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::store::ProjectStore;
use crate::sync::poison_lock::lock;

impl Checkpoints {
    pub(super) fn store_lock(&self, store: &ProjectStore) -> Arc<RwLock<()>> {
        let mut stores = lock(&self.inner.stores);

        stores.entry(store.dir().to_owned()).or_default().clone()
    }

    /* index migration runs exclusive, before captures are admitted */
    pub(super) async fn read_store(&self, store: &ProjectStore) -> OwnedRwLockReadGuard<()> {
        let gate = self.store_lock(store);

        if !store.has_raw_mark() {
            let _exclusive = gate.write().await;
            let migrating = store.clone();
            let outcome =
                tokio::task::spawn_blocking(move || migrating.drop_unmarked_indexes()).await;

            match outcome {
                Ok(Ok(())) => {}
                Ok(Err(error)) => tracing::warn!(%error, "index migration failed"),
                Err(error) => tracing::warn!(%error, "index migration task failed"),
            }
        }

        gate.read_owned().await
    }
}
