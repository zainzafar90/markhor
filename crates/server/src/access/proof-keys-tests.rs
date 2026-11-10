use std::time::Duration;

use super::*;
use crate::access::proof_test_signer::{new_key, public_key};

async fn rig() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();

    (dir, store)
}

#[tokio::test]
async fn a_bind_fills_the_cache_and_the_first_key_wins() {
    let (_dir, store) = rig().await;
    let proofs = DeviceProofs::load(&store).await.unwrap();
    let first = public_key(&new_key());
    let second = public_key(&new_key());

    proofs.bind(&store, "dev", first, 1).await.unwrap();

    assert_eq!(proofs.bind(&store, "dev", second, 2).await.unwrap(), first);
    assert_eq!(proofs.key_of("dev"), Some(first));
}

#[tokio::test]
async fn a_dropped_bind_still_fills_the_cache() {
    let (_dir, store) = rig().await;
    let proofs = DeviceProofs::load(&store).await.unwrap();
    let key = public_key(&new_key());

    /* drop the future mid-write */
    let _ = tokio::time::timeout(Duration::ZERO, proofs.bind(&store, "dev", key, 1)).await;

    for _ in 0..100 {
        if proofs.key_of("dev").is_some() {
            break;
        }

        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    assert_eq!(proofs.key_of("dev"), Some(key));
}
