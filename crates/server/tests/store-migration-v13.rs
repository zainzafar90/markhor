#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::agent_controls::{PermissionMode, PlanMode};
use markhor_contract::block::ConversationList;
use markhor_contract::event::Event;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::flow::{journal, set_subagents};
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

fn start(dir: &std::path::Path) -> TestServer {
    let fakes = [Harness::Claude, Harness::Codex]
        .map(|harness| (harness, FakeAdapter::new(Barriers::new())));

    TestServer::start_harnesses(dir, fakes.to_vec())
}

#[tokio::test]
async fn v13_chats_gain_their_agents_native_mode_and_old_events_still_parse() {
    let dir = tempfile::tempdir().unwrap();
    let server = start(dir.path());
    let client = server.client();
    let [claude, codex] = [ConversationId::new_v7(), ConversationId::new_v7()];

    for (id, harness) in [(claude, "claude"), (codex, "codex")] {
        let body = json!({ "conversation_id": id, "harness": harness });

        assert_eq!(client.post("/v1/conversations", &body).await.status, 201);
    }

    assert_eq!(set_subagents(&client, codex, "on").await.status, 200);
    server.stop();
    undo_to(&database(dir.path()), 13);

    let server = start(dir.path());
    let client = server.client();
    let list: ConversationList = client.get("/v1/conversations").await.json();
    let mode = |id: ConversationId| {
        let chat = list
            .conversations
            .iter()
            .find(|chat| chat.conversation_id == id)
            .unwrap();

        (chat.permission_mode, chat.plan, chat.effort.clone())
    };
    let changed = journal(&client)
        .await
        .into_iter()
        .find_map(|event| match event.event {
            Event::ConversationSettingsChanged {
                permission_mode, ..
            } => Some(permission_mode),
            _ => None,
        });

    assert_eq!(
        mode(claude),
        (PermissionMode::Ask, PlanMode::Off, "default".to_owned())
    );
    assert_eq!(mode(codex).0, PermissionMode::AutoAcceptEdits);
    assert_eq!(changed, Some(PermissionMode::AutoAcceptEdits));
    server.stop();
}
