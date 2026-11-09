use std::time::Duration;

use markhor_contract::ids::ConversationId;

use crate::checkpoint::attempt::Job;
use crate::checkpoint::store_lock_tests::fixture;

#[tokio::test]
async fn index_migration_waits_for_running_captures() {
    let dir = tempfile::tempdir().unwrap();
    let (checkpoints, store, _) = fixture(dir.path()).await;
    let running = checkpoints.store_lock(&store).read_owned().await;
    let job = Job::new(
        store.clone(),
        ConversationId::new_v7(),
        &dir.path().join("repo"),
        None,
    );

    std::fs::remove_file(store.dir().join("info/raw-index")).unwrap();

    let capture = checkpoints.attempt(job, Duration::from_secs(5));

    tokio::pin!(capture);

    assert!(
        tokio::time::timeout(Duration::from_millis(200), &mut capture)
            .await
            .is_err(),
        "indexes dropped under a running capture"
    );
    drop(running);
    assert!(capture.await.is_ok());
}
