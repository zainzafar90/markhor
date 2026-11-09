use std::time::Instant;

use markhor_contract::adapter::Adapter;
use markhor_contract::warm::{WarmCap, WarmChatsSettings};

use crate::warm::reaper::tests::{park_one, warm_chats};

const OFF: WarmChatsSettings = WarmChatsSettings {
    enabled: false,
    cap: WarmCap::Two,
};

#[tokio::test]
async fn with_warm_chats_off_background_work_is_not_listed_as_warm() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;

    fake.mark_warm_busy(chat, true);
    warm.apply(OFF).await.unwrap();

    assert!(warm.warm_ids().is_empty(), "listed as a warm chat");
    assert_eq!(fake.warm_chats(), vec![chat], "background work was killed");
}

#[tokio::test]
async fn an_agent_kept_for_background_work_ends_with_that_work() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;

    fake.mark_warm_busy(chat, true);
    warm.apply(OFF).await.unwrap();
    warm.reap(Instant::now()).await;
    assert_eq!(fake.warm_chats(), vec![chat], "released while working");

    fake.mark_warm_busy(chat, false);
    warm.reap(Instant::now()).await;

    assert!(fake.warm_chats().is_empty(), "kept after its work ended");
}
