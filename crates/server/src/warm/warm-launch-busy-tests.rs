use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::{Adapter, AdapterEvent};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::event::RunEndStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, RunId};

use crate::adapter_select::Adapters;
use crate::process::own::ProcessIdentity;
use crate::run::record::RunOutcome;
use crate::store::handle::Store;
use crate::warm::chats::WarmChats;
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

    let refused = warm
        .before_turn(chat, RunId::new_v7(), &changed_launch(chat), None)
        .await;

    assert!(refused.is_err());
    assert_eq!(warm.warm_ids(), vec![chat]);
    assert_eq!(fake.warm_chats(), vec![chat], "background work was killed");
}

#[tokio::test]
async fn a_launch_change_still_ends_an_idle_parked_agent() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;

    assert!(
        warm.before_turn(chat, RunId::new_v7(), &changed_launch(chat), None)
            .await
            .is_ok()
    );
    assert!(fake.warm_chats().is_empty());
}

#[tokio::test]
async fn switching_harness_never_ends_a_busy_parked_agent() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let (parked, other) = (
        FakeAdapter::new(Barriers::new()),
        FakeAdapter::new(Barriers::new()),
    );
    let entries: Vec<(Harness, Arc<dyn Adapter>)> = vec![
        (Harness::Fake, parked.clone()),
        (Harness::Codex, other.clone()),
    ];
    let warm = WarmChats::load(
        store,
        Arc::new(Adapters::new(entries).unwrap()),
        Default::default(),
    )
    .await
    .unwrap();
    let chat = ConversationId::new_v7();
    let request = parked_request(chat);
    let mut handle = parked.start_turn(request.clone()).unwrap();

    while let Some(event) = handle.events.recv().await {
        if matches!(event, AdapterEvent::Ended { .. }) {
            break;
        }
    }

    let ended = RunOutcome::Ended {
        status: RunEndStatus::Completed,
        error: None,
        reason: None,
    };

    warm.settle(
        chat,
        WarmFingerprint::of(Harness::Fake, &request),
        ProcessIdentity::NoProcess,
        &ended,
    )
    .await;
    parked.mark_warm_busy(chat, true);

    let switched = WarmFingerprint::of(Harness::Codex, &request);

    assert!(
        warm.before_turn(chat, RunId::new_v7(), &switched, None)
            .await
            .is_err()
    );
    assert_eq!(
        parked.warm_chats(),
        vec![chat],
        "background work was killed"
    );
}

#[tokio::test]
async fn a_move_is_refused_while_a_parked_agent_has_background_work() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;

    assert!(warm.refuse_busy_move(chat).is_ok());

    fake.mark_warm_busy(chat, true);

    assert!(warm.refuse_busy_move(chat).is_err());
    assert_eq!(fake.warm_chats(), vec![chat], "background work was killed");
}
