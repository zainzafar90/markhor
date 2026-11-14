#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use support::mcp::McpWorld;

#[tokio::test]
async fn a_new_chat_gets_a_tool_server_that_hides_the_users_own_servers() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("[fake:hang] one").await;
    let attach = world.started(caller.chat).await.spawn.mcp.unwrap();

    assert!(!attach.own_mcp);
    world.server.stop();
}

#[tokio::test]
async fn turning_own_servers_on_reaches_the_next_chat_and_reads_back() {
    let world = McpWorld::start().await;
    let path = format!("/v1/projects/{}/agent-tools", world.project);

    assert_eq!(
        world.client.get(&path).await.value()["own_mcp"],
        json!(false)
    );
    world
        .post_switches(json!({ "enabled": true, "show": true, "own_mcp": true }))
        .await;
    assert_eq!(
        world.client.get(&path).await.value()["own_mcp"],
        json!(true)
    );

    let caller = world.caller("[fake:hang] one").await;
    let attach = world.started(caller.chat).await.spawn.mcp.unwrap();

    assert!(attach.own_mcp);
    world.server.stop();
}

#[tokio::test]
async fn flipping_own_servers_ends_the_live_token_of_a_running_chat() {
    let world = McpWorld::start().await;

    world.set_tools(true).await;

    let caller = world.caller("[fake:hang] lead").await;

    assert!(!caller.mcp.call("whoami", json!({})).await.is_error);
    world
        .post_switches(json!({ "enabled": true, "own_mcp": true }))
        .await;

    assert_eq!(caller.mcp.ping_status().await, 401);
    world.server.stop();
}
