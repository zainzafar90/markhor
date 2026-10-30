#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::str::FromStr;

use markhor_adapter_fake::{Point, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;
use serde_json::json;
use support::flow::wait_status;
use support::mcp::McpWorld;
use support::mcp_chats::{chat_id, create, lead_in};
use uuid::Uuid;

#[tokio::test]
async fn a_settings_change_that_keeps_the_mode_does_not_wait_for_a_launch() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "full_access").await;

    world.fake.push_script(
        Script::new()
            .session()
            .text("working ")
            .barrier(Point::MidStream)
            .completed(),
    );
    world.fake.barriers().arm(Point::MidStream);

    let made = lead.mcp.ok("create_chat", create("k1", "first job")).await;
    let child = chat_id(made["chat_id"].as_str().unwrap());

    world.fake.barriers().wait_reached(Point::MidStream).await;
    world.set_mode(child, "full_access").await;

    let queued = lead
        .mcp
        .ok(
            "send_message",
            json!({ "key": "m1", "chat_id": child, "text": "second job" }),
        )
        .await;
    let command = CommandId(Uuid::from_str(queued["command_id"].as_str().unwrap()).unwrap());

    world.fake.barriers().arm(Point::AfterCeilingCheck);
    world.fake.barriers().release(Point::MidStream);
    world
        .fake
        .barriers()
        .wait_reached(Point::AfterCeilingCheck)
        .await;

    /* a launch is mid-start; changes that keep the mode must not queue behind it */
    let path = format!("/v1/conversations/{}/settings", lead.chat);
    let keep = json!({ "permission_mode": "full_access" });
    let raise = json!({ "effort": "high" });
    let both = async {
        let same_mode = world.client.post(&path, &keep).await;

        (same_mode, world.client.post(&path, &raise).await)
    };
    let (same_mode, effort) = tokio::time::timeout(std::time::Duration::from_secs(5), both)
        .await
        .expect("a settings change waited for the launch");

    assert_eq!(same_mode.status, 200);
    assert_eq!(effort.status, 200);

    world.fake.barriers().release(Point::AfterCeilingCheck);
    wait_status(&world.client, child, command, CommandStatus::Completed).await;
    world.server.stop();
}
