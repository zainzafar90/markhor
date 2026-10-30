#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{HANG_DIRECTIVE, Point};
use markhor_contract::command::CommandStatus;
use markhor_contract::reply::{ErrorCode, ErrorReply};
use markhor_contract::warm::WarmChatsReply;

use support::agent_cli::{finished_update, new_chat};
use support::agent_update::{slow_success, start, world};
use support::control::reached;
use support::flow::{command_status, send_new, wait_status};

#[tokio::test]
async fn an_update_is_refused_while_a_chat_of_that_agent_is_running() {
    let world = world(slow_success, Duration::from_secs(30));
    let client = world.server.client();
    let chat = new_chat(&client, "codex").await;
    let running = send_new(&client, chat, &format!("{HANG_DIRECTIVE} hold")).await;

    wait_status(&client, chat, running, CommandStatus::Running).await;

    let refused = start(&client).await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(refused.json::<ErrorReply>().error, ErrorCode::RunActive);
    assert!(
        refused.body.contains("Codex is running in 1 chat"),
        "{}",
        refused.body
    );
    assert_eq!(world.fakes.count("update"), 0, "the updater must not start");
}

#[tokio::test]
async fn a_message_sent_during_an_update_waits_in_the_queue_and_runs_after_it() {
    let world = world(slow_success, Duration::from_secs(30));
    let client = world.server.client();
    let chat = new_chat(&client, "codex").await;

    assert_eq!(start(&client).await.status, 202);

    let waiting = send_new(&client, chat, "hello after the update").await;

    tokio::time::sleep(Duration::from_millis(700)).await;

    assert_eq!(
        command_status(&client, chat, waiting).await,
        CommandStatus::Queued,
        "a run started while the agent was being replaced"
    );

    finished_update(&client, "codex").await;
    wait_status(&client, chat, waiting, CommandStatus::Completed).await;
}

#[tokio::test]
async fn an_update_ends_the_parked_agents_of_that_agent_first() {
    let world = world(slow_success, Duration::from_secs(30));
    let client = world.server.client();
    let chat = new_chat(&client, "codex").await;
    let sent = send_new(&client, chat, "park me").await;

    wait_status(&client, chat, sent, CommandStatus::Completed).await;

    let parked: WarmChatsReply = client.get("/v1/settings/warm-chats").await.json();

    assert_eq!(
        parked.warm,
        vec![chat],
        "the chat must be parked before the update"
    );
    assert_eq!(start(&client).await.status, 202);

    let after: WarmChatsReply = client.get("/v1/settings/warm-chats").await.json();

    assert!(
        after.warm.is_empty(),
        "a parked agent still holds the old binary"
    );
}

#[tokio::test]
async fn a_pass_that_cleared_the_hold_cannot_claim_after_the_update_admits() {
    let world = world(slow_success, Duration::from_secs(30));
    let client = world.server.client();
    let chat = new_chat(&client, "codex").await;

    world.barriers.arm(Point::BeforeClaim);

    let waiting = send_new(&client, chat, "slips past the hold").await;

    reached(&world.barriers, Point::BeforeClaim).await;

    assert_eq!(start(&client).await.status, 202);

    world.barriers.release(Point::BeforeClaim);
    tokio::time::sleep(Duration::from_millis(700)).await;

    assert_eq!(
        command_status(&client, chat, waiting).await,
        CommandStatus::Queued,
        "a run claimed while the agent was being replaced"
    );

    finished_update(&client, "codex").await;
    wait_status(&client, chat, waiting, CommandStatus::Completed).await;
}
