use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::{Adapter, AdapterError, Capabilities, TurnHandle, TurnRequest};
use markhor_contract::background_task::{
    BackgroundPoll, BackgroundTask, BackgroundTaskKind, ChatTasks, ShowBackgroundTasks,
};
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;

use super::{forget_background_tasks, poll_background_tasks};
use crate::adapter_select::Adapters;
use crate::store::handle::Store;
use crate::warm::chats::WarmChats;

/* an agent that answers pulls with a set list */
struct Pulled {
    inner: Arc<FakeAdapter>,
    told: Mutex<Vec<ChatTasks>>,
    pulls: AtomicUsize,
    forgotten: Mutex<Vec<ConversationId>>,
}

impl Pulled {
    fn new(told: Vec<ChatTasks>) -> Arc<Self> {
        Arc::new(Self {
            inner: FakeAdapter::new(Barriers::new()),
            told: Mutex::new(told),
            pulls: AtomicUsize::new(0),
            forgotten: Mutex::default(),
        })
    }
}

impl Adapter for Pulled {
    fn capabilities(&self) -> Capabilities {
        self.inner.capabilities()
    }

    fn start_turn(&self, request: TurnRequest) -> Result<TurnHandle, AdapterError> {
        self.inner.start_turn(request)
    }

    fn poll_background(&self) -> BackgroundPoll {
        self.pulls.fetch_add(1, Ordering::SeqCst);

        let told = self.told.lock().unwrap().clone();

        Box::pin(std::future::ready(told))
    }

    fn forget_background(&self, conversation_id: ConversationId) {
        self.forgotten.lock().unwrap().push(conversation_id);
    }
}

fn child() -> BackgroundTask {
    BackgroundTask {
        id: "ses_child".to_owned(),
        kind: BackgroundTaskKind::Agent,
        description: "Sub-agent".to_owned(),
    }
}

async fn world(harness: Harness, agent: &Arc<Pulled>) -> (tempfile::TempDir, Store, Arc<Adapters>) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.sqlite3"))
        .await
        .unwrap();
    let dynamic: Arc<dyn Adapter> = agent.clone();
    let adapters = Arc::new(Adapters::new(vec![(harness, dynamic)]).unwrap());

    (dir, store, adapters)
}

#[tokio::test]
async fn a_tick_pulls_once_and_the_told_list_lands_for_that_chat() {
    let chat = ConversationId::new_v7();
    let agent = Pulled::new(vec![(chat, vec![child()])]);
    let (_dir, store, adapters) = world(Harness::Opencode, &agent).await;

    poll_background_tasks(&store, &adapters).await;

    assert_eq!(agent.pulls.load(Ordering::SeqCst), 1);
    assert_eq!(store.background_tasks().snapshot(chat).0, vec![child()]);
}

#[tokio::test]
async fn every_tick_is_one_pull_and_an_empty_answer_clears_the_list() {
    let chat = ConversationId::new_v7();
    let agent = Pulled::new(vec![(chat, vec![child()])]);
    let (_dir, store, adapters) = world(Harness::Opencode, &agent).await;

    poll_background_tasks(&store, &adapters).await;
    *agent.told.lock().unwrap() = vec![(chat, Vec::new())];
    poll_background_tasks(&store, &adapters).await;

    assert_eq!(agent.pulls.load(Ordering::SeqCst), 2);
    assert!(store.background_tasks().snapshot(chat).0.is_empty());
}

#[tokio::test]
async fn a_switched_off_agent_is_never_pulled() {
    let agent = Pulled::new(vec![(ConversationId::new_v7(), vec![child()])]);
    let (_dir, store, adapters) = world(Harness::Opencode, &agent).await;

    store.background_tasks().set_shown(ShowBackgroundTasks {
        opencode: false,
        ..ShowBackgroundTasks::default()
    });
    poll_background_tasks(&store, &adapters).await;

    assert_eq!(agent.pulls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn releasing_a_chat_empties_its_list_and_tells_the_agent_to_forget_it() {
    let chat = ConversationId::new_v7();
    let agent = Pulled::new(vec![(chat, vec![child()])]);
    let (_dir, store, adapters) = world(Harness::Opencode, &agent).await;

    poll_background_tasks(&store, &adapters).await;
    forget_background_tasks(&store, &adapters, chat, Harness::Opencode);

    assert!(store.background_tasks().snapshot(chat).0.is_empty());
    assert_eq!(*agent.forgotten.lock().unwrap(), vec![chat]);
}

#[tokio::test]
async fn the_warm_reapers_tick_is_the_one_pull() {
    let chat = ConversationId::new_v7();
    let agent = Pulled::new(vec![(chat, vec![child()])]);
    let (_dir, store, adapters) = world(Harness::Opencode, &agent).await;
    let warm = WarmChats::load(store.clone(), adapters, Default::default())
        .await
        .unwrap();

    warm.reap(std::time::Instant::now()).await;

    assert_eq!(agent.pulls.load(Ordering::SeqCst), 1);
    assert_eq!(store.background_tasks().snapshot(chat).0, vec![child()]);
}
