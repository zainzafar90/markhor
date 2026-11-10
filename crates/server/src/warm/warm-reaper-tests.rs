use std::sync::Arc;
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::{Adapter, AdapterEvent, TurnRequest};
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::event::RunEndStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};
use markhor_contract::warm::{WarmCap, WarmChatsSettings};

use crate::adapter_select::Adapters;
use crate::process::own::ProcessIdentity;
use crate::run::record::RunOutcome;
use crate::store::handle::Store;
use crate::warm::chats::WarmChats;
use crate::warm::policy::{BUSY_PIN, IDLE_TIMEOUT, WarmFingerprint};
use crate::warm::store::read_settings;

pub(in crate::warm) async fn warm_chats(
    dir: &std::path::Path,
) -> (Arc<WarmChats>, Arc<FakeAdapter>) {
    let store = Store::open(&dir.join("markhor.sqlite3")).await.unwrap();
    let fake = FakeAdapter::new(Barriers::new());
    let adapter: Arc<dyn Adapter> = fake.clone();
    let adapters = Adapters::new(vec![(Harness::Fake, adapter)]).unwrap();

    (
        WarmChats::load(store, Arc::new(adapters), Default::default())
            .await
            .unwrap(),
        fake,
    )
}

/* the turn that leaves one agent parked */
pub(in crate::warm) fn parked_request(chat: ConversationId) -> TurnRequest {
    TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: chat,
        cwd: "/".into(),
        text: "hello".into(),
        images: Vec::new(),
        model: None,
        native_session_id: NativeSessionId("s".into()),
        resume: false,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::Ask,
            plan: PlanMode::Off,
            effort: None,
            options: Default::default(),
        },
        keep_warm: true,
        cut: None,
        spawn: Default::default(),
    }
}

/* one real fake turn leaves its agent parked */
async fn park(warm: &Arc<WarmChats>, fake: &FakeAdapter, chat: ConversationId) {
    let request = parked_request(chat);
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
        reason: None,
    };

    warm.settle(chat, fingerprint, ProcessIdentity::NoProcess, &completed)
        .await;
}

pub(in crate::warm) async fn park_one(warm: &Arc<WarmChats>, fake: &FakeAdapter) -> ConversationId {
    let chat = ConversationId::new_v7();

    park(warm, fake, chat).await;

    chat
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
async fn a_parked_agent_with_background_work_outlives_the_idle_timeout() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;
    let parked = Instant::now();

    fake.mark_warm_busy(chat, true);
    warm.reap(parked + IDLE_TIMEOUT + Duration::from_secs(1))
        .await;
    assert_eq!(fake.warm_chats(), vec![chat], "busy work was killed");

    warm.reap(parked + BUSY_PIN + Duration::from_secs(1)).await;
    assert!(fake.warm_chats().is_empty(), "the pin has a limit");
}

#[tokio::test]
async fn with_warm_chats_off_background_work_runs_on_until_it_goes_idle() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;
    let off = WarmChatsSettings {
        enabled: false,
        cap: WarmCap::Two,
    };

    fake.mark_warm_busy(chat, true);
    warm.apply(off).await.unwrap();
    assert_eq!(fake.warm_chats(), vec![chat], "background work was killed");

    fake.mark_warm_busy(chat, false);
    warm.reap(Instant::now()).await;
    assert!(
        warm.warm_ids().is_empty(),
        "an idle agent outlived warm off"
    );
}

#[tokio::test]
async fn releasing_an_older_generation_spares_the_chats_newer_agent() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;
    let old = warm.candidates()[0].generation;

    park(&warm, &fake, chat).await;
    warm.release(chat, Some(old)).await;

    assert_eq!(warm.warm_ids(), vec![chat]);
    assert_eq!(fake.warm_chats(), vec![chat], "a newer agent was killed");
}

#[tokio::test]
async fn an_agent_that_died_while_parked_is_forgotten() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, fake) = warm_chats(dir.path()).await;
    let chat = park_one(&warm, &fake).await;

    fake.release_warm(chat).await.unwrap();
    warm.reap(Instant::now()).await;

    assert!(warm.warm_ids().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn racing_settings_writes_leave_memory_matching_the_database() {
    let dir = tempfile::tempdir().unwrap();
    let (warm, _) = warm_chats(dir.path()).await;

    for round in 0..300 {
        let writes = [true, false].map(|enabled| {
            let warm = warm.clone();
            let settings = WarmChatsSettings {
                enabled,
                cap: WarmCap::Two,
            };

            tokio::spawn(async move { warm.apply(settings).await })
        });

        for write in writes {
            write.await.unwrap().unwrap();
        }

        let stored = warm.store.read(|conn| read_settings(conn)).await.unwrap();

        assert_eq!(warm.settings(), stored, "round {round}");
    }
}
