use markhor_contract::adapter::Adapter;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;

use crate::warm::policy::WarmFingerprint;
use crate::warm::reaper::tests::{park_one, parked_request, warm_chats};

fn changed_launch(chat: ConversationId) -> WarmFingerprint {
    let mut request = parked_request(chat);

    request.subagents = Subagents::Off;

    WarmFingerprint::of(Harness::Fake, &request)
}

#[tokio::test]
async fn a_launch_change_never_ends_a_parked_agent_with_background_work() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;

    fake.mark_warm_busy(chat, true);

    let refused = warm.before_turn(chat, &changed_launch(chat)).await;

    assert!(refused.is_err());
    assert_eq!(warm.warm_ids(), vec![chat]);
    assert_eq!(fake.warm_chats(), vec![chat], "background work was killed");
}

#[tokio::test]
async fn a_launch_change_still_ends_an_idle_parked_agent() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;

    assert!(warm.before_turn(chat, &changed_launch(chat)).await.is_ok());
    assert!(fake.warm_chats().is_empty());
}
