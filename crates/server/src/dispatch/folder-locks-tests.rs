use super::*;

fn locks() -> Arc<FolderLocks> {
    FolderLocks::new(Arc::new(Notify::new()))
}

#[tokio::test]
async fn a_held_folder_blocks_a_claim_and_a_second_acquire() {
    let locks = locks();
    let guard = locks.acquire("/a", Duration::from_secs(1)).await.unwrap();

    assert!(guard.is_some());
    assert!(
        locks
            .claim_unless_held("/a", async { 1 })
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(
        locks.claim_unless_held("/b", async { 1 }).await.unwrap(),
        Some(1)
    );
    assert!(
        locks
            .acquire("/a", Duration::from_millis(20))
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn a_waiter_gets_the_folder_when_the_holder_finishes() {
    let locks = locks();
    let first = locks.acquire("/a", Duration::from_secs(1)).await.unwrap();
    let waiting = tokio::spawn({
        let locks = locks.clone();

        async move {
            locks
                .acquire("/a", Duration::from_secs(5))
                .await
                .unwrap()
                .is_some()
        }
    });

    tokio::time::sleep(Duration::from_millis(30)).await;
    drop(first);

    assert!(waiting.await.unwrap());
    assert!(
        locks
            .claim_unless_held("/a", async { 1 })
            .await
            .unwrap()
            .is_some()
    );
}

#[tokio::test]
async fn releasing_wakes_the_scheduler() {
    let scheduler = Arc::new(Notify::new());
    let locks = FolderLocks::new(scheduler.clone());
    let guard = locks.acquire("/a", Duration::from_secs(1)).await.unwrap();

    drop(guard);

    tokio::time::timeout(Duration::from_millis(200), scheduler.notified())
        .await
        .unwrap();
}

#[tokio::test]
async fn parent_and_child_folders_exclude_actions_and_claims() {
    let locks = locks();
    let guard = locks
        .acquire("/a/pkg", Duration::from_secs(1))
        .await
        .unwrap();

    assert!(guard.is_some());

    for folder in ["/a", "/a/pkg", "/a/pkg/src"] {
        assert!(
            locks
                .claim_unless_held(folder, async { 1 })
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            locks
                .acquire(folder, Duration::from_millis(10))
                .await
                .unwrap()
                .is_none()
        );
    }

    assert_eq!(
        locks
            .claim_unless_held("/a/pkg-two", async { 1 })
            .await
            .unwrap(),
        Some(1)
    );
}

#[tokio::test]
async fn sibling_subdirectories_share_the_worktree_admission() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    let initialized = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(repo)
        .status()
        .unwrap();

    assert!(initialized.success());
    std::fs::create_dir(repo.join("a")).unwrap();
    std::fs::create_dir(repo.join("b")).unwrap();

    let locks = locks();
    let a = repo.join("a");
    let b = repo.join("b");
    let held = locks
        .acquire(a.to_str().unwrap(), Duration::ZERO)
        .await
        .unwrap();

    assert!(held.is_some());
    assert!(
        locks
            .claim_unless_held(b.to_str().unwrap(), async { 1 })
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        locks
            .acquire(b.to_str().unwrap(), Duration::ZERO)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn terminal_and_script_admission_refuses_a_held_folder() {
    let locks = locks();
    let guard = locks
        .acquire_or_busy("/activity", Duration::ZERO)
        .await
        .unwrap();
    let reached = std::sync::atomic::AtomicBool::new(false);
    let admitted = locks
        .admit_folders(async { Ok(vec!["/activity".into()]) }, async {
            reached.store(true, std::sync::atomic::Ordering::SeqCst);
        })
        .await;

    assert!(admitted.is_err());
    assert!(!reached.load(std::sync::atomic::Ordering::SeqCst));
    drop(guard);
    assert!(
        locks
            .admit_folders(async { Ok(vec!["/activity".into()]) }, async { true })
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn holds_reports_a_held_folder_until_its_guard_drops() {
    let locks = locks();
    let guard = locks.acquire("/a", Duration::ZERO).await.unwrap();

    assert!(locks.holds("/a").unwrap());
    assert!(!locks.holds("/b").unwrap());

    drop(guard);

    assert!(!locks.holds("/a").unwrap());
}
