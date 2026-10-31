#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use tokio::sync::Notify;

use super::*;
use crate::dispatch::folder_locks::FolderLocks;

#[tokio::test]
async fn a_dropped_request_keeps_the_lock_until_the_write_ends() {
    let locks = FolderLocks::new(Arc::new(Notify::new()));
    let guard = locks.acquire("/a", Duration::from_secs(1)).await.unwrap();
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let request = tokio::spawn(save_holding(guard.unwrap(), move || {
        started_tx.send(()).unwrap();
        release_rx.recv().unwrap();

        Ok(())
    }));

    tokio::task::spawn_blocking(move || started_rx.recv().unwrap())
        .await
        .unwrap();
    request.abort();
    let _ = request.await;

    assert!(
        locks
            .acquire("/a", Duration::from_millis(50))
            .await
            .unwrap()
            .is_none(),
        "lock released while the write was still running"
    );

    release_tx.send(()).unwrap();

    assert!(
        locks
            .acquire("/a", Duration::from_secs(2))
            .await
            .unwrap()
            .is_some()
    );
}
