#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::command::CommandStatus;
use serde_json::json;
use support::flow::{send_new, wait_status};
use support::mcp::{McpClient, McpWorld};
use support::workspace::new_chat;

#[tokio::test]
async fn with_agent_tools_off_no_agent_spawn_carries_a_token_and_only_the_origin_marker_is_added() {
    let world = McpWorld::start().await;

    world
        .post_switches(json!({ "enabled": false, "show": false }))
        .await;

    let (chat, _) = new_chat(&world.client, world.project, "in_folder").await;

    send_new(&world.client, chat, "plain").await;

    let request = world.started(chat).await;

    assert!(request.spawn.mcp.is_none());
    assert_eq!(request.spawn.origin, Some(chat.to_string()));
    world.server.stop();
}

#[tokio::test]
async fn turning_the_setting_on_gives_the_next_turn_a_loopback_url_and_its_own_token() {
    let world = McpWorld::start().await;

    assert_eq!(world.set_tools(true).await.status, 200);

    let first = world.caller("[fake:hang] one").await;
    let second = world.caller("[fake:hang] two").await;
    let one = world.started(first.chat).await.spawn.mcp.unwrap();
    let two = world.started(second.chat).await.spawn.mcp.unwrap();

    assert!(one.url.starts_with("http://127.0.0.1:"), "{}", one.url);
    assert_ne!(one.token.reveal(), two.token.reveal());
    world.server.stop();
}

#[tokio::test]
async fn the_setting_reads_back_and_a_new_project_starts_with_chat_tools_off_and_show_on() {
    let world = McpWorld::start().await;
    let path = format!("/v1/projects/{}/agent-tools", world.project);
    let before = world.client.get(&path).await.value();

    assert_eq!(before["enabled"], json!(false));
    assert_eq!(before["show"], json!(true));
    world.set_tools(true).await;

    assert_eq!(
        world.client.get(&path).await.value()["enabled"],
        json!(true)
    );
    world.server.stop();
}

#[tokio::test]
async fn a_token_is_dead_once_its_run_has_ended() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;
    world
        .client
        .post(
            "/v1/settings/warm-chats",
            &json!({ "enabled": false, "cap": "two" }),
        )
        .await;

    let caller = world.caller("quick").await;

    wait_status(
        &world.client,
        caller.chat,
        caller.command,
        CommandStatus::Completed,
    )
    .await;
    caller.mcp.wait_until_refused().await;
    world.server.stop();
}

#[tokio::test]
async fn turning_the_setting_off_ends_every_live_token_of_the_project() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("[fake:hang] lead").await;

    assert!(!caller.mcp.call("whoami", json!({})).await.is_error);
    world.set_tools(false).await;

    assert_eq!(caller.mcp.ping_status().await, 401);
    world.server.stop();
}

#[tokio::test]
async fn archiving_the_chat_ends_its_token() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("[fake:hang] lead").await;
    let path = format!("/v1/conversations/{}/archive", caller.chat);
    let archived = world
        .client
        .post(&path, &json!({ "remove_worktree": false }))
        .await;

    assert_eq!(archived.status, 200, "{}", archived.body);
    assert_eq!(caller.mcp.ping_status().await, 401);
    world.server.stop();
}

#[tokio::test]
async fn an_agent_tool_token_opens_nothing_on_the_device_api() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("[fake:hang] lead").await;
    let attach = world.started(caller.chat).await.spawn.mcp.unwrap();
    let mut device_client = world.client.clone();

    device_client.token = Some(attach.token.reveal().to_owned());

    let reply = device_client.get("/v1/conversations").await;

    assert_eq!(reply.status, 401, "{}", reply.body);
    world.server.stop();
}

#[tokio::test]
async fn the_server_access_token_opens_nothing_on_the_agent_tool_port() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("[fake:hang] lead").await;
    let attach = world.started(caller.chat).await.spawn.mcp.unwrap();
    let intruder = McpClient::at(&attach.url, &world.server.token);

    assert_eq!(intruder.ping_status().await, 401);
    world.server.stop();
}

#[tokio::test]
async fn a_browser_page_or_a_rebound_name_cannot_reach_the_agent_tool_port() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("[fake:hang] lead").await;
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }).to_string();
    let client = caller.mcp.client();
    let page = client
        .send(
            "POST",
            "/mcp",
            &[("Origin", "https://evil.example")],
            Some(&ping),
        )
        .await;
    let rebound = caller
        .mcp
        .raw_with_host(
            "evil.example",
            &json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }),
        )
        .await;

    assert_eq!(page.status, 403);
    assert_eq!(rebound.status, 403);
    world.server.stop();
}

#[tokio::test]
async fn the_agent_tool_listener_is_on_the_loopback_address_only() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("[fake:hang] lead").await;
    let url = world.started(caller.chat).await.spawn.mcp.unwrap().url;
    let address: std::net::SocketAddr = url
        .trim_start_matches("http://")
        .trim_end_matches("/mcp")
        .parse()
        .unwrap();

    assert!(address.ip().is_loopback());
    assert_ne!(address.port(), world.server.addr.port());
    world.server.stop();
}
