use std::sync::Arc;
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::AdapterNote;
use markhor_contract::background_task::{BackgroundTask, BackgroundTaskKind};
use markhor_contract::block::ConversationSummary;
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;

use crate::support::client::Client;
use crate::support::flow::{create_conversation, send_new, wait_status};
use crate::support::outcome::summary;
use crate::support::server::TestServer;

pub fn start(dir: &std::path::Path) -> (TestServer, Arc<FakeAdapter>) {
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start_harnesses(dir, vec![(Harness::Claude, adapter.clone())]);

    (server, adapter)
}

pub fn task(id: usize) -> BackgroundTask {
    BackgroundTask {
        id: format!("t{id}"),
        kind: BackgroundTaskKind::Command,
        description: format!("job {id}"),
    }
}

/* a ran chat has a secret mask */
pub async fn chat_that_ran(client: &Client) -> ConversationId {
    let chat = create_conversation(client).await;
    let command = send_new(client, chat, "hi").await;

    wait_status(client, chat, command, CommandStatus::Completed).await;

    chat
}

pub async fn tell(adapter: &FakeAdapter, note: AdapterNote) {
    assert!(adapter.notes.send(note).await);
}

pub async fn tasks_note(adapter: &FakeAdapter, chat: ConversationId, count: usize) {
    let tasks = (0..count).map(task).collect();

    tell(
        adapter,
        AdapterNote::BackgroundTasks {
            conversation_id: chat,
            tasks,
        },
    )
    .await;
}

pub async fn until(
    client: &Client,
    chat: ConversationId,
    ready: impl Fn(&ConversationSummary) -> bool,
) -> ConversationSummary {
    let deadline = Instant::now() + Duration::from_secs(10);

    loop {
        let chat_summary = summary(client, chat).await;

        if ready(&chat_summary) {
            return chat_summary;
        }

        assert!(Instant::now() < deadline, "the summary never changed");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
