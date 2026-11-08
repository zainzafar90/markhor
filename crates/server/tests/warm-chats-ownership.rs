#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, CHILD_DIRECTIVE, FakeAdapter, Point, Script};
use markhor_contract::adapter::Adapter;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::ConversationId;
use markhor_contract::warm::WarmChatsReply;
use serde_json::json;

use support::client::Client;
use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::{database, wait_gone};
use support::server::TestServer;

const WARM: &str = "/v1/settings/warm-chats";

async fn turn(client: &Client, chat: ConversationId, text: &str, status: CommandStatus) {
    let command = send_new(client, chat, text).await;

    wait_status(client, chat, command, status).await;
}

async fn warm_ids(client: &Client) -> Vec<ConversationId> {
    let reply: WarmChatsReply = client.get(WARM).await.json();

    reply.warm
}

fn warm_rows(dir: &std::path::Path) -> i64 {
    database(dir)
        .query_row("SELECT COUNT(*) FROM warm_processes", [], |row| row.get(0))
        .unwrap()
}

fn parked_group(dir: &std::path::Path) -> u32 {
    database(dir)
        .query_row("SELECT process_group FROM warm_processes", [], |row| {
            row.get(0)
        })
        .unwrap()
}

#[tokio::test]
async fn a_rejected_warm_start_ends_the_parked_agent_so_none_escapes_the_cap() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    turn(&client, chat, "warm it", CommandStatus::Completed).await;
    adapter.fail_next_start("cwd is not an existing directory");
    turn(&client, chat, "rejected", CommandStatus::Failed).await;

    assert!(warm_ids(&client).await.is_empty());
    assert!(
        adapter.warm_chats().is_empty(),
        "adapter kept an untracked agent"
    );
}

#[tokio::test]
async fn a_refused_turn_leaves_the_parked_agent_alive_for_the_next_one() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    turn(&client, chat, "warm it", CommandStatus::Completed).await;
    adapter.refuse_next_turn("image \"big.gif\" is over 5 MiB");
    turn(&client, chat, "refused", CommandStatus::Failed).await;

    assert_eq!(warm_ids(&client).await, vec![chat]);
    assert_eq!(adapter.warm_chats(), vec![chat], "the agent was stopped");
}

#[tokio::test]
async fn an_agent_whose_warm_record_cannot_be_written_is_ended_not_parked() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    database(dir.path())
        .execute_batch(
            "CREATE TRIGGER no_warm BEFORE INSERT ON warm_processes
             BEGIN SELECT RAISE(FAIL, 'injected'); END;",
        )
        .unwrap();
    turn(
        &client,
        chat,
        &format!("{CHILD_DIRECTIVE} park me"),
        CommandStatus::Completed,
    )
    .await;

    assert!(warm_ids(&client).await.is_empty());
    assert!(
        adapter.warm_chats().is_empty(),
        "an unrecorded agent stayed"
    );
}

#[tokio::test]
async fn a_reused_agent_keeps_its_warm_record_while_its_run_record_failed() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let child = format!("{CHILD_DIRECTIVE} park me");

    turn(&client, chat, &child, CommandStatus::Completed).await;
    database(dir.path())
        .execute_batch(
            "CREATE TRIGGER no_run BEFORE INSERT ON run_processes
             BEGIN SELECT RAISE(FAIL, 'injected'); END;",
        )
        .unwrap();
    adapter.push_script(
        Script::new()
            .session()
            .barrier(Point::MidStream)
            .completed(),
    );
    barriers.arm(Point::MidStream);

    let command = send_new(&client, chat, "again").await;

    barriers.wait_reached(Point::MidStream).await;
    wait_status(&client, chat, command, CommandStatus::Running).await;
    assert_eq!(
        warm_rows(dir.path()),
        1,
        "the live agent lost its only owner"
    );
    barriers.release(Point::MidStream);
    wait_status(&client, chat, command, CommandStatus::Completed).await;
}

#[tokio::test]
async fn shutdown_ends_parked_agents_even_while_the_adapter_lives_on() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    turn(
        &client,
        chat,
        &format!("{CHILD_DIRECTIVE} park me"),
        CommandStatus::Completed,
    )
    .await;

    let group = parked_group(dir.path());

    server.stop();

    assert!(adapter.warm_chats().is_empty(), "shutdown left it parked");
    wait_gone(group).await;
    assert_eq!(warm_rows(dir.path()), 0);
}

#[tokio::test]
async fn archiving_during_a_turn_leaves_no_parked_agent_after_it() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    adapter.push_script(
        Script::new()
            .session()
            .barrier(Point::MidStream)
            .completed(),
    );
    barriers.arm(Point::MidStream);

    let command = send_new(&client, chat, "working").await;

    barriers.wait_reached(Point::MidStream).await;

    let path = format!("/v1/conversations/{chat}/archive");

    assert_eq!(client.post(&path, &json!({})).await.status, 200);
    barriers.release(Point::MidStream);
    wait_status(&client, chat, command, CommandStatus::Completed).await;

    assert!(warm_ids(&client).await.is_empty());
    assert!(
        adapter.warm_chats().is_empty(),
        "an archived chat went warm"
    );
}
