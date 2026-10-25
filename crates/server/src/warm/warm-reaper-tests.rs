use std::sync::Arc;
use std::time::{Duration, Instant};

use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::adapter::{Adapter, AdapterEvent, TurnRequest};
use zenro_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use zenro_contract::chat_settings::Subagents;
use zenro_contract::harness::Harness;
use zenro_contract::ids::{ConversationId, NativeSessionId, RunId};

use zenro_contract::event::RunEndStatus;

use crate::adapter_select::Adapters;
use crate::run::record::RunOutcome;
use crate::store::handle::Store;
use crate::warm::chats::WarmChats;
use crate::warm::policy::{IDLE_TIMEOUT, WarmFingerprint};

async fn warm_chats(dir: &std::path::Path) -> (Arc<WarmChats>, Arc<FakeAdapter>) {
    let store = Store::open(&dir.join("zenro.sqlite3")).await.unwrap();
    let fake = FakeAdapter::new(Barriers::new());
    let adapter: Arc<dyn Adapter> = fake.clone();
    let adapters = Adapters::new(vec![(Harness::Fake, adapter)]).unwrap();

    (
        WarmChats::load(store, Arc::new(adapters)).await.unwrap(),
        fake,
    )
}

/* one real fake turn leaves its agent parked */
async fn park_one(warm: &WarmChats, fake: &FakeAdapter) -> ConversationId {
    let request = TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: ConversationId::new_v7(),
        cwd: "/".into(),
        text: "hello".into(),
        model: None,
        native_session_id: NativeSessionId("s".into()),
        resume: false,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::Ask,
            plan: PlanMode::Off,
            effort: None,
        },
        keep_warm: true,
    };
    let mut handle = fake.start_turn(request.clone()).unwrap();

    while let Some(event) = handle.events.recv().await {
        if matches!(event, AdapterEvent::Ended { .. }) {
            break;
        }
    }

    let fingerprint = WarmFingerprint::of(Harness::Fake, &request);

    let completed = RunOutcome::Ended {
        status: RunEndStatus::Completed,
        error: None,
    };

    warm.settle(request.conversation_id, fingerprint, None, &completed)
        .await;

    request.conversation_id
}

#[tokio::test]
async fn a_parked_agent_lives_until_the_idle_timeout_then_is_ended() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;
    let parked = Instant::now();

    warm.reap(parked + IDLE_TIMEOUT - Duration::from_secs(60))
        .await;
    assert_eq!(warm.warm_ids(), vec![chat]);
    assert_eq!(fake.warm_chats(), vec![chat]);

    warm.reap(parked + IDLE_TIMEOUT + Duration::from_secs(1))
        .await;
    assert!(warm.warm_ids().is_empty());
    assert!(fake.warm_chats().is_empty(), "the agent itself ended");
}

#[tokio::test]
async fn an_agent_that_died_while_parked_is_forgotten() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;

    fake.release_warm(chat);
    warm.reap(Instant::now()).await;

    assert!(warm.warm_ids().is_empty());
}
