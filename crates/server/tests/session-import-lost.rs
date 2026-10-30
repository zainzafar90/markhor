#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script, Step};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use markhor_contract::run_end::{CONTEXT_LOST_TEXT, IMPORTED_CONTEXT_LOST_TEXT, RunNotice};

use support::flow::{create_conversation, page, send_new, wait_status};
use support::import::{SESSION, fake_session, import, project_at};
use support::server::TestServer;
use support::workspace::home;

async fn notices(client: &support::client::Client, chat: ConversationId) -> Vec<String> {
    page(client, chat)
        .await
        .blocks
        .into_iter()
        .filter_map(|block| match block.kind {
            BlockKind::Notice { text } => Some(text),
            _ => None,
        })
        .collect()
}

fn lost_then_done() -> Script {
    Script::new()
        .step(Step::Emit(AdapterEvent::Notice(RunNotice::context_lost())))
        .end(TurnEndStatus::Completed, None)
}

#[tokio::test]
async fn an_imported_chat_says_its_imported_history_is_forgotten_when_the_session_is_lost() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;
    let chat = ConversationId::new_v7();

    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 4));
    assert_eq!(
        import(&client, project, "fake", SESSION, chat).await.status,
        201
    );
    adapter.push_script(lost_then_done());

    let turn = send_new(&client, chat, "go on").await;

    wait_status(&client, chat, turn, CommandStatus::Completed).await;
    assert_eq!(
        notices(&client, chat).await,
        vec![IMPORTED_CONTEXT_LOST_TEXT.to_owned()]
    );
}

#[tokio::test]
async fn a_chat_started_in_markhor_keeps_the_plain_lost_session_notice() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    adapter.push_script(lost_then_done());

    let turn = send_new(&client, chat, "hello").await;

    wait_status(&client, chat, turn, CommandStatus::Completed).await;
    assert_eq!(
        notices(&client, chat).await,
        vec![CONTEXT_LOST_TEXT.to_owned()]
    );
}
