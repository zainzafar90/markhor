use super::*;

#[tokio::test]
async fn a_save_lock_deadline_returns_git_busy_without_releasing_the_holder() {
    let locks = FolderLocks::new(Arc::new(Notify::new()));
    let held = locks
        .acquire_or_busy("/save", Duration::ZERO)
        .await
        .unwrap();
    let result = locks
        .acquire_or_busy("/save", Duration::from_millis(10))
        .await;
    let error = match result {
        Ok(_) => panic!("a second save acquired the held folder"),
        Err(error) => error,
    };

    assert_eq!(error.code(), ErrorCode::GitBusy);
    assert!(
        locks
            .claim_unless_held("/save", async { () })
            .await
            .unwrap()
            .is_none()
    );
    drop(held);
    assert!(locks.acquire_or_busy("/save", Duration::ZERO).await.is_ok());
}
