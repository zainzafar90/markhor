#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use support::flow::send_new;
use support::mcp::{Caller, McpWorld};
use support::workspace::{home, new_chat};

const SHOW_TOOLS: [&str; 2] = ["show_file", "next_step"];
const PNG: [u8; 12] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];

async fn listed(caller: &Caller) -> Vec<String> {
    let reply = caller.mcp.rpc("tools/list", json!({})).await;

    reply["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_owned())
        .collect()
}

async fn world_with(body: Value) -> (McpWorld, Caller) {
    let world = McpWorld::start().await;

    assert_eq!(world.post_switches(body).await.status, 200);

    let caller = world.caller("[fake:hang] show").await;

    (world, caller)
}

#[tokio::test]
async fn with_only_show_on_the_server_lists_and_runs_only_the_two_show_tools() {
    let (world, caller) = world_with(json!({ "enabled": false, "show": true })).await;

    assert_eq!(listed(&caller).await, SHOW_TOOLS);
    assert!(
        caller
            .mcp
            .call("next_step", json!({ "recap": "Done." }))
            .await
            .json()
            == json!({ "recap": "Done." })
    );

    let refused = caller.mcp.call("whoami", json!({})).await;

    assert!(refused.is_error);
    assert_eq!(refused.text, "this tool is turned off for this project");
    world.server.stop();
}

#[tokio::test]
async fn with_only_the_chat_switch_on_the_two_show_tools_are_absent_and_refused() {
    let (world, caller) = world_with(json!({ "enabled": true })).await;
    let names = listed(&caller).await;

    assert_eq!(names.len(), 10);
    assert!(!names.iter().any(|name| SHOW_TOOLS.contains(&name.as_str())));

    let refused = caller
        .mcp
        .call("show_file", json!({ "files": ["a"] }))
        .await;

    assert!(refused.is_error);
    assert_eq!(refused.text, "this tool is turned off for this project");
    assert!(
        caller
            .mcp
            .call("next_step", json!({ "recap": "x" }))
            .await
            .is_error
    );
    world.server.stop();
}

#[tokio::test]
async fn with_both_on_all_twelve_tools_are_listed() {
    let (world, caller) = world_with(json!({ "enabled": true, "show": true })).await;

    assert_eq!(listed(&caller).await.len(), 12);
    world.server.stop();
}

#[tokio::test]
async fn with_both_off_a_turn_gets_no_agent_server() {
    let world = McpWorld::start().await;

    world
        .post_switches(json!({ "enabled": false, "show": false }))
        .await;

    let (chat, _) = new_chat(&world.client, world.project, "in_folder").await;

    send_new(&world.client, chat, "[fake:hang] none").await;

    assert!(world.started(chat).await.spawn.mcp.is_none());
    world.server.stop();
}

#[tokio::test]
async fn a_new_project_gets_the_show_tools_and_not_the_chat_tools() {
    let world = McpWorld::start().await;
    let caller = world.caller("[fake:hang] default").await;

    assert_eq!(listed(&caller).await, SHOW_TOOLS);
    world.server.stop();
}

#[tokio::test]
async fn turning_show_off_ends_the_projects_tokens() {
    let (world, caller) = world_with(json!({ "enabled": false, "show": true })).await;

    assert_eq!(
        world
            .post_switches(json!({ "enabled": false }))
            .await
            .status,
        200
    );
    caller.mcp.wait_until_refused().await;
    world.server.stop();
}

#[tokio::test]
async fn the_settings_reply_carries_show_and_a_missing_show_means_off() {
    let world = McpWorld::start().await;
    let on = world
        .post_switches(json!({ "enabled": false, "show": true }))
        .await
        .value();
    let path = format!("/v1/projects/{}/agent-tools", world.project);
    let read = world.client.get(&path).await.value();
    let off = world
        .post_switches(json!({ "enabled": true }))
        .await
        .value();

    assert_eq!(
        (on["enabled"].clone(), on["show"].clone()),
        (json!(false), json!(true))
    );
    assert_eq!(read["show"], json!(true));
    assert_eq!(
        (off["enabled"].clone(), off["show"].clone()),
        (json!(true), json!(false))
    );
    world.server.stop();
}

#[tokio::test]
async fn show_file_describes_files_and_refuses_the_whole_call_when_one_is_bad() {
    let (world, caller) = world_with(json!({ "enabled": false, "show": true })).await;
    let folder = home(&world.server).join("site");

    std::fs::write(folder.join("shot.png"), PNG).unwrap();
    std::fs::write(folder.join("notes.txt"), "secret words").unwrap();

    let ok = caller
        .mcp
        .ok(
            "show_file",
            json!({ "files": ["shot.png", folder.join("notes.txt")], "caption": " Result " }),
        )
        .await;

    assert_eq!(
        ok,
        json!({
            "files": [
                { "path": "shot.png", "size": 12, "kind": "image" },
                { "path": "notes.txt", "size": 12, "kind": "file" }
            ],
            "caption": "Result"
        })
    );

    let refused = caller
        .mcp
        .call(
            "show_file",
            json!({ "files": ["shot.png", "/tmp/shot.png"] }),
        )
        .await;

    assert!(refused.is_error);
    assert!(
        refused
            .text
            .contains("`/tmp/shot.png` is outside this chat's folder")
    );
    assert!(!refused.text.contains("secret words"));
    world.server.stop();
}
