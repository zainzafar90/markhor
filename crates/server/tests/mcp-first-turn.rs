#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use serde_json::json;
use support::flow::send_new;
use support::mcp::{McpClient, McpWorld};
use support::workspace::new_chat;

/* a real wait here is seconds; load adds ms */
const EXTRA_BOUND: Duration = Duration::from_millis(1000);

async fn first_turn(world: &McpWorld) -> (Duration, Option<McpClient>) {
    let (chat, _) = new_chat(&world.client, world.project, "in_folder").await;
    let begun = Instant::now();

    send_new(&world.client, chat, "[fake:hang] first").await;

    let request = world.started(chat).await;
    let took = begun.elapsed();
    let mcp = request
        .spawn
        .mcp
        .map(|attach| McpClient::at(&attach.url, attach.token.reveal()));

    (took, mcp)
}

async fn world_with_show(show: bool) -> McpWorld {
    let world = McpWorld::start().await;

    world
        .post_switches(json!({ "enabled": false, "show": show }))
        .await;

    world
}

#[tokio::test]
async fn the_pre_start_path_with_show_on_is_no_slower_than_with_show_off() {
    let off = world_with_show(false).await;
    let on = world_with_show(true).await;
    let (without, no_mcp) = first_turn(&off).await;
    let (with, mcp) = first_turn(&on).await;

    assert!(no_mcp.is_none());
    assert!(mcp.is_some());
    assert!(
        with < without + EXTRA_BOUND,
        "show on took {with:?}, show off {without:?}"
    );
    off.server.stop();
    on.server.stop();
}

#[tokio::test]
async fn the_agent_server_answers_the_cli_handshake_at_once_on_a_first_turn() {
    let world = world_with_show(true).await;
    let (_, mcp) = first_turn(&world).await;
    let mcp = mcp.expect("show on attaches the agent server");
    let begun = Instant::now();

    mcp.rpc("initialize", json!({})).await;
    mcp.rpc("tools/list", json!({})).await;

    assert!(begun.elapsed() < EXTRA_BOUND, "{:?}", begun.elapsed());
    world.server.stop();
}
