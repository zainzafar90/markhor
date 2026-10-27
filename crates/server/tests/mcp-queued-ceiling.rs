#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::str::FromStr;

use serde_json::json;
use support::flow::wait_status;
use support::mcp::McpWorld;
use support::mcp_chats::{chat_id, create, lead_in};
use uuid::Uuid;
use zenro_adapter_fake::{Point, Script};
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::CommandId;

#[tokio::test]
async fn work_queued_before_the_parent_was_lowered_does_not_run_above_the_new_ceiling() {
    let world = McpWorld::start().await;
    let lead = lead_in(&world, "full_access").await;

    /* the child's first turn stops half way, so the next message waits in its queue */
    world.fake.push_script(
        Script::new()
            .session()
            .text("working ")
            .barrier(Point::MidStream)
            .completed(),
    );
    world.fake.barriers().arm(Point::MidStream);

    let made = lead.mcp.ok("create_chat", create("k1", "first job")).await;
    let child = made["chat_id"].as_str().unwrap().to_owned();

    world.fake.barriers().wait_reached(Point::MidStream).await;
    world.set_mode(chat_id(&child), "full_access").await;

    let queued = lead
        .mcp
        .ok(
            "send_message",
            json!({ "key": "m1", "chat_id": child, "text": "second job" }),
        )
        .await;
    let command = CommandId(Uuid::from_str(queued["command_id"].as_str().unwrap()).unwrap());

    world.set_mode(lead.chat, "ask").await;
    world.fake.barriers().release(Point::MidStream);

    wait_status(
        &world.client,
        chat_id(&child),
        command,
        CommandStatus::Failed,
    )
    .await;

    let runs = world
        .fake
        .starts()
        .into_iter()
        .filter(|request| request.conversation_id == chat_id(&child))
        .count();

    assert_eq!(runs, 1);
    world.server.stop();
}
