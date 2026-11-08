use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::Adapter;
use markhor_contract::reply::ErrorCode;
use tokio::sync::Notify;

use crate::dispatch::folder_locks::FolderLocks;
use crate::warm::reaper::tests::{park_one, warm_chats};

#[tokio::test]
async fn a_release_that_never_settles_times_out_instead_of_holding_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;

    park_one(&warm, &fake).await;
    fake.hang_releases();

    let locks = FolderLocks::new(Arc::new(Notify::new()));
    let guard = locks
        .acquire("/", Duration::from_secs(1))
        .await
        .unwrap()
        .unwrap();
    let error = warm
        .quiesce_within(&guard, Duration::from_millis(50))
        .await
        .unwrap_err();

    assert_eq!(error.code(), ErrorCode::GitTimeout);
}

#[tokio::test]
async fn unknown_native_activity_refuses_the_folder_instead_of_releasing() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;

    fake.release_warm(chat).await.unwrap();

    let locks = FolderLocks::new(Arc::new(Notify::new()));
    let guard = locks
        .acquire("/", Duration::from_secs(1))
        .await
        .unwrap()
        .unwrap();
    let error = warm.quiesce_folder(&guard).await.unwrap_err();

    assert_eq!(error.code(), ErrorCode::RunActive);
    assert_eq!(warm.warm_ids(), vec![chat]);
}
