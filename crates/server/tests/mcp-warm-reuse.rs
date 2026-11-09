#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::CHILD_DIRECTIVE;
use markhor_contract::adapter::Adapter;
use markhor_contract::command::CommandStatus;
use serde_json::json;
use support::flow::{send_new, wait_status};
use support::mcp::McpWorld;

async fn turn(world: &McpWorld, chat: markhor_contract::ids::ConversationId, text: &str) {
    let command = send_new(&world.client, chat, text).await;

    wait_status(&world.client, chat, command, CommandStatus::Completed).await;
}

#[tokio::test]
async fn a_parked_agent_keeps_its_token_and_the_next_turn_reuses_it_warm() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("quick").await;

    wait_status(
        &world.client,
        caller.chat,
        caller.command,
        CommandStatus::Completed,
    )
    .await;
    assert_eq!(caller.mcp.ping_status().await, 200);
    assert!(caller.mcp.call("whoami", json!({})).await.is_error);

    send_new(&world.client, caller.chat, "[fake:hang] again").await;
    wait_for_starts(&world, 2).await;

    assert_eq!(world.fake.warm_starts(), vec![false, true]);
    assert!(!caller.mcp.call("whoami", json!({})).await.is_error);
    world.server.stop();
}

#[tokio::test]
async fn a_call_before_the_reused_agent_starts_already_names_the_new_run() {
    use markhor_adapter_fake::Point;

    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("quick").await;

    wait_status(
        &world.client,
        caller.chat,
        caller.command,
        CommandStatus::Completed,
    )
    .await;
    world.fake.barriers().arm(Point::AfterCeilingCheck);
    send_new(&world.client, caller.chat, "[fake:hang] again").await;
    world
        .fake
        .barriers()
        .wait_reached(Point::AfterCeilingCheck)
        .await;

    let early = caller.mcp.call("whoami", json!({})).await;

    world.fake.barriers().release(Point::AfterCeilingCheck);
    assert!(!early.is_error, "{}", early.text);
    world.server.stop();
}

async fn wait_for_starts(world: &McpWorld, count: usize) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);

    while world.fake.starts().len() < count {
        assert!(std::time::Instant::now() < deadline, "no second start");
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn the_token_a_reused_turn_was_minted_is_never_left_live() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("quick").await;

    wait_status(
        &world.client,
        caller.chat,
        caller.command,
        CommandStatus::Completed,
    )
    .await;
    turn(&world, caller.chat, "again").await;

    let second = world.fake.starts().pop().unwrap().spawn.mcp.unwrap();
    let minted = support::mcp::McpClient::at(&second.url, second.token.reveal());

    assert_eq!(minted.ping_status().await, 401);
    world.server.stop();
}

#[tokio::test]
async fn archiving_the_chat_ends_the_parked_agents_token() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("quick").await;

    wait_status(
        &world.client,
        caller.chat,
        caller.command,
        CommandStatus::Completed,
    )
    .await;
    assert_eq!(caller.mcp.ping_status().await, 200);

    let path = format!("/v1/conversations/{}/archive", caller.chat);
    let archived = world
        .client
        .post(&path, &json!({ "remove_worktree": false }))
        .await;

    assert_eq!(archived.status, 200, "{}", archived.body);
    caller.mcp.wait_until_refused().await;
    world.server.stop();
}

#[tokio::test]
async fn turning_tools_off_between_turns_ends_the_token_and_starts_cold() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("quick").await;

    wait_status(
        &world.client,
        caller.chat,
        caller.command,
        CommandStatus::Completed,
    )
    .await;
    world.set_tools(false).await;
    assert_eq!(caller.mcp.ping_status().await, 401);

    turn(&world, caller.chat, "again").await;

    assert_eq!(world.fake.warm_starts(), vec![false, false]);
    world.server.stop();
}

#[tokio::test]
async fn a_cold_start_after_the_parked_agent_died_keeps_its_fresh_token_live() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller(&format!("{CHILD_DIRECTIVE} park me")).await;

    wait_status(
        &world.client,
        caller.chat,
        caller.command,
        CommandStatus::Completed,
    )
    .await;

    let group: u32 = world
        .database()
        .query_row("SELECT process_group FROM warm_processes", [], |row| {
            row.get(0)
        })
        .unwrap();

    /* SAFETY: signals the test's own fake agent group */
    unsafe { libc::kill(-(group as libc::pid_t), libc::SIGKILL) };

    while !world.fake.warm_chats().is_empty() {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }

    send_new(&world.client, caller.chat, "[fake:hang] again").await;
    wait_for_starts(&world, 2).await;

    let cold = world.fake.starts().pop().unwrap().spawn.mcp.unwrap();
    let fresh = support::mcp::McpClient::at(&cold.url, cold.token.reveal());

    assert_eq!(world.fake.warm_starts(), vec![false, false]);
    assert!(!fresh.call("whoami", json!({})).await.is_error);
    assert_eq!(caller.mcp.ping_status().await, 401);
    world.server.stop();
}
