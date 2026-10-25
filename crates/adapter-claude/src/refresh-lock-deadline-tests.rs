use std::sync::Arc;
use std::time::Duration;

use tokio::time::Instant;

use super::RefreshLock;

#[test]
fn test_injection_keeps_refresh_guard_pointer_sized() {
    assert_eq!(
        std::mem::size_of::<RefreshLock>(),
        std::mem::size_of::<usize>()
    );
}

#[tokio::test]
async fn stalled_metadata_cannot_block_the_refresh_deadline() {
    let root = tempfile::tempdir().unwrap();
    let mut lock = RefreshLock::in_config(Some(root.path()));

    let directory = Arc::get_mut(lock.root.as_mut().unwrap()).unwrap();

    directory.metadata_delay = Some(Duration::from_millis(300));

    let started = Instant::now();

    lock.settle_within(Duration::from_millis(40)).await;

    assert!(
        started.elapsed() < Duration::from_millis(200),
        "metadata blocked the async deadline: {:?}",
        started.elapsed()
    );
}
