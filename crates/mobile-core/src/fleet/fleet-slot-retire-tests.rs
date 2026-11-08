use std::sync::Arc;

use crate::fleet::fleet_kit::{ENV_A, ENV_B, Vaults, open, pair_server};

#[tokio::test(flavor = "multi_thread")]
async fn a_removed_slot_is_released_once_its_handles_finish() {
    let dir = tempfile::tempdir().unwrap();
    let vaults = Arc::new(Vaults::default());
    let fleet = open(dir.path(), &vaults);
    let first = pair_server(ENV_A, true).await;
    let second = pair_server(ENV_B, true).await;

    fleet.pair_claim(first.link("one")).await.unwrap();

    let id = fleet
        .pair_claim(second.link("two"))
        .await
        .unwrap()
        .server_id;
    let handle = fleet.inner.slot(&id).unwrap();
    let watch = Arc::downgrade(&handle);

    fleet.remove(id.clone()).unwrap();

    assert!(fleet.inner.slot(&id).is_none());
    assert!(watch.upgrade().is_some(), "a handle in flight keeps it");

    drop(handle);

    /* a listener callback may still hold it briefly */
    for _ in 0..40 {
        if watch.strong_count() == 0 {
            break;
        }

        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }

    assert!(watch.upgrade().is_none());
}
