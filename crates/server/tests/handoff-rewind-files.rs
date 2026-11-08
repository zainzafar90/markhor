#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::sync::Arc;

use markhor_adapter_fake::{FakeAdapter, Point, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::block::{BlockKind, ConversationList};
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId, ProjectId};
use serde_json::json;

use support::checkpoint::{read, write};
use support::client::Client;
use support::control::reached;
use support::flow::{page, send_new, wait_status};
use support::handoff::{pick, start};
use support::rewind::{rewind, shown};
use support::workspace::{home, make_repo};

async fn edit_turn(
    client: &Client,
    chat: ConversationId,
    agent: &Arc<FakeAdapter>,
    edit: (&Path, &str),
) {
    let barriers = agent.barriers();

    agent.push_script(
        Script::new()
            .session()
            .text("working")
            .barrier(Point::MidStream)
            .end(TurnEndStatus::Completed, None),
    );
    barriers.arm(Point::MidStream);

    let command = send_new(client, chat, "go").await;

    reached(&barriers, Point::MidStream).await;
    write(edit.0, "README.md", edit.1);
    barriers.release(Point::MidStream);
    wait_status(client, chat, command, CommandStatus::Completed).await;
}

async fn second_user_block(client: &Client, chat: ConversationId) -> String {
    let mut users: Vec<_> = page(client, chat)
        .await
        .blocks
        .into_iter()
        .filter(|block| matches!(block.kind, BlockKind::UserText { .. }))
        .collect();

    users.sort_by_key(|block| block.ordinal);

    users.remove(1).block_id.0
}

#[tokio::test]
async fn a_rewind_across_a_switch_with_files_restores_them_and_the_first_agent() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = ProjectId::new_v7();
    let opened = json!({
        "project_id": project,
        "path": repo.to_str().unwrap(),
        "default_harness": "claude"
    });

    assert_eq!(client.post("/v1/projects/open", &opened).await.status, 201);
    let chat = ConversationId::new_v7();
    let body = json!({
        "conversation_id": chat,
        "project_id": project,
        "mode": "in_folder",
        "harness": "claude"
    });
    let created = client.post("/v1/conversations", &body).await;

    assert_eq!(created.status, 201, "{}", created.body);
    edit_turn(&client, chat, &agents.claude, (&repo, "claude\n")).await;

    let after_first = read(&repo, "README.md");

    assert_eq!(pick(&client, chat, "codex").await.status, 200);
    edit_turn(&client, chat, &agents.codex, (&repo, "codex\n")).await;

    assert_ne!(read(&repo, "README.md"), after_first);

    let second = second_user_block(&client, chat).await;
    let expected = shown(&client, chat).await;
    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &second,
        expected,
        Some(vec!["README.md"]),
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["state"]["files_restored"], 1);
    assert_eq!(read(&repo, "README.md"), after_first);

    let list: ConversationList = client.get("/v1/conversations").await.json();
    let agent = list
        .conversations
        .iter()
        .find(|summary| summary.conversation_id == chat)
        .unwrap()
        .harness;

    assert_eq!(agent, Harness::Claude);
    server.stop();
}
