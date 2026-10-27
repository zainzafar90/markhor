use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use crate::checkpoint::scratch::{GRACE, trim_all};
use crate::checkpoint::store::ProjectStore;
use crate::sync::poison_lock::lock;

/* stores with an expiry timer running */
pub(super) static WATCHED: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Mutex::default);

/* snapshots go once old; a timer ends the lifetime when reads stop */
pub fn expire_later(store: &ProjectStore) {
    watch(store, GRACE, GRACE);
}

pub(super) fn watch(store: &ProjectStore, every: Duration, grace: Duration) {
    if !lock(&WATCHED).insert(store.dir().to_owned()) {
        return;
    }

    let store = store.clone();

    tokio::spawn(async move {
        loop {
            tokio::time::sleep(every).await;

            let swept = store.clone();
            let _ = tokio::task::spawn_blocking(move || trim_all(&swept, grace)).await;
            let mut watched = lock(&WATCHED);

            if fs::read_dir(store.live_root()).is_ok_and(|mut left| left.next().is_some()) {
                continue;
            }

            watched.remove(store.dir());

            return;
        }
    });
}
