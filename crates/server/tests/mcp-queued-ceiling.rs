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

#[tokio::test]
async fn lowering_both_chats_after_the_claim_does_not_launch_the_claimed_full_access() {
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

    /* the claim reads the child's mode, then waits here while both chats are lowered */
    world.fake.barriers().arm(Point::AfterClaim);
    world.fake.barriers().release(Point::MidStream);
    world.fake.barriers().wait_reached(Point::AfterClaim).await;
    world.set_mode(child, "ask").await;
    world.set_mode(lead.chat, "ask").await;
    world.fake.barriers().release(Point::AfterClaim);

    wait_status(&world.client, child, command, CommandStatus::Failed).await;
    world.server.stop();
}

#[tokio::test]
async fn lowering_the_parent_waits_while_a_checked_claim_is_being_launched() {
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

    /* the check passed against full_access; lowering now must not slip in before the launch */
    let lowering = tokio::spawn({
        let client = world.client.clone();
        let path = format!("/v1/conversations/{}/settings", lead.chat);

        async move {
            client
                .post(&path, &json!({ "permission_mode": "ask" }))
                .await
        }
    });

    tokio::time::sleep(std::time::Duration::from_millis(400)).await;
    assert!(
        !lowering.is_finished(),
        "the lowering did not wait for the launch"
    );

    world.fake.barriers().release(Point::AfterCeilingCheck);
    wait_status(&world.client, child, command, CommandStatus::Completed).await;
    assert_eq!(lowering.await.unwrap().status, 200);
    world.server.stop();
}
