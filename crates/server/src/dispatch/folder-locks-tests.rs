use super::*;

fn locks() -> Arc<FolderLocks> {
    FolderLocks::new(Arc::new(Notify::new()))
}

#[tokio::test]
async fn a_held_folder_blocks_a_claim_and_a_second_acquire() {
    let locks = locks();
    let guard = locks.acquire("/a", Duration::from_secs(1)).await;

    assert!(guard.is_some());
    assert!(locks.claim_unless_held("/a", async { 1 }).await.is_none());
    assert_eq!(locks.claim_unless_held("/b", async { 1 }).await, Some(1));
    assert!(
        locks
            .acquire("/a", Duration::from_millis(20))
            .await
            .is_none()
    );
}

#[tokio::test]
async fn a_waiter_gets_the_folder_when_the_holder_finishes() {
    let locks = locks();
    let first = locks.acquire("/a", Duration::from_secs(1)).await;
    let waiting = tokio::spawn({
        let locks = locks.clone();

        async move { locks.acquire("/a", Duration::from_secs(5)).await.is_some() }
    });

    tokio::time::sleep(Duration::from_millis(30)).await;
    drop(first);

    assert!(waiting.await.unwrap());
    assert!(locks.claim_unless_held("/a", async { 1 }).await.is_some());
}

#[tokio::test]
async fn releasing_wakes_the_scheduler() {
    let scheduler = Arc::new(Notify::new());
    let locks = FolderLocks::new(scheduler.clone());
    let guard = locks.acquire("/a", Duration::from_secs(1)).await;

    drop(guard);

    tokio::time::timeout(Duration::from_millis(200), scheduler.notified())
        .await
        .unwrap();
}

#[tokio::test]
async fn parent_and_child_folders_exclude_actions_and_claims() {
    let locks = locks();
    let guard = locks.acquire("/a/pkg", Duration::from_secs(1)).await;

    assert!(guard.is_some());

    for folder in ["/a", "/a/pkg", "/a/pkg/src"] {
        assert!(locks.claim_unless_held(folder, async { 1 }).await.is_none());
        assert!(
            locks
                .acquire(folder, Duration::from_millis(10))
                .await
                .is_none()
        );
    }

    assert_eq!(
        locks.claim_unless_held("/a/pkg-two", async { 1 }).await,
        Some(1)
    );
}
