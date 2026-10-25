#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use zenro_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use zenro_contract::block::{Block, BlockKind};
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::{CommandId, ConversationId, RunId};

use support::client::Client;
use support::flow::{create_conversation, for_command, journal, page, send_new, wait_status};
use support::server::TestServer;
use support::steer::{started_run, steer};

struct Live {
    server: TestServer,
    adapter: Arc<FakeAdapter>,
    chat: ConversationId,
    first: CommandId,
    run: RunId,
}

/* a turn paused mid-stream, ready to steer */
async fn live_turn(dir: &std::path::Path) -> Live {
    let adapter = FakeAdapter::new(Barriers::new());
    let script = Script::new()
        .session()
        .text("before ")
        .barrier(Point::MidStream)
        .text("after")
        .completed();

    adapter.push_script(script);
    adapter.barriers().arm(Point::MidStream);

    let server = TestServer::start(dir, adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let first = send_new(&client, chat, "build it").await;

    adapter.barriers().wait_reached(Point::MidStream).await;

    let run = started_run(&client, chat).await;

    Live {
        server,
        adapter,
        chat,
        first,
        run,
    }
}

fn position(blocks: &[Block], wanted: impl Fn(&Block) -> bool) -> usize {
    blocks.iter().position(wanted).expect("block present")
}

fn text_is(block: &Block, wanted: &str) -> bool {
    matches!(&block.kind, BlockKind::AssistantText { text } if text == wanted)
}

#[tokio::test]
async fn a_steer_lands_in_the_live_turn_and_later_work_sits_under_it() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let id = CommandId::new_v7();
    let reply = steer(&client, live.chat, id, live.run, "use staging").await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(
        reply.value()["status"],
        "steering",
        "stored before delivery"
    );

    wait_status(&client, live.chat, id, CommandStatus::Delivered).await;
    live.adapter.barriers().release(Point::MidStream);
    wait_status(&client, live.chat, live.first, CommandStatus::Completed).await;

    let mut blocks = page(&client, live.chat).await.blocks;

    blocks.sort_by_key(|block| block.ordinal);

    let before = position(&blocks, |block| text_is(block, "before "));
    let steered = position(&blocks, |block| block.command_id == Some(id));
    let after = position(&blocks, |block| text_is(block, "after"));
    let events = journal(&client).await;

    assert!(before < steered && steered < after, "{blocks:#?}");
    assert_eq!(live.adapter.steers()[0].text, "use staging");
    assert_eq!(for_command(&events, "run.steer_delivered", id), 1);
    assert_eq!(live.adapter.starts().len(), 1, "no new turn, no interrupt");
}

#[tokio::test]
async fn a_steer_the_agent_never_took_runs_once_as_the_next_turn_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let ids = [
        CommandId::new_v7(),
        CommandId::new_v7(),
        CommandId::new_v7(),
    ];
    let queued = send_new(&client, live.chat, "queued before the steers").await;

    live.adapter.hold_steers(true);

    for (index, id) in ids.iter().enumerate() {
        let text = format!("steer {index}");

        assert_eq!(
            steer(&client, live.chat, *id, live.run, &text).await.status,
            201
        );
    }

    live.adapter.barriers().release(Point::MidStream);
    wait_status(&client, live.chat, queued, CommandStatus::Completed).await;

    let starts: Vec<String> = live
        .adapter
        .starts()
        .iter()
        .map(|start| start.text.clone())
        .collect();
    let events = journal(&client).await;

    assert_eq!(
        starts,
        [
            "build it",
            "steer 0",
            "steer 1",
            "steer 2",
            "queued before the steers"
        ],
        "missed steers run first, in the order sent"
    );

    for id in ids {
        assert_eq!(for_command(&events, "command.requeued", id), 1);
        assert_eq!(for_command(&events, "run.steer_delivered", id), 0);
    }
}

#[tokio::test]
async fn a_replayed_steer_returns_its_first_receipt_and_reaches_the_agent_once() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let id = CommandId::new_v7();
    let first = steer(&client, live.chat, id, live.run, "once").await;
    let again = steer(&client, live.chat, id, live.run, "once").await;
    let changed = steer(&client, live.chat, id, live.run, "twice").await;

    assert_eq!(first.status, 201);
    assert_eq!(again.status, 200);
    assert_eq!(again.value()["replayed"], true);
    assert_eq!(changed.value()["error"], "command_id_conflict");

    wait_status(&client, live.chat, id, CommandStatus::Delivered).await;
    live.adapter.barriers().release(Point::MidStream);

    assert_eq!(live.adapter.steers().len(), 1);
}

#[tokio::test]
async fn after_stop_a_steer_is_refused_and_nothing_is_stored() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let stop = serde_json::json!({
        "command_id": CommandId::new_v7(),
        "kind": "interrupt",
        "text": "",
        "settings": { "model": null },
        "expected_run_id": live.run,
    });
    let path = format!("/v1/conversations/{}/commands", live.chat);

    assert_eq!(client.post(&path, &stop).await.status, 201);

    let refused = steer(
        &client,
        live.chat,
        CommandId::new_v7(),
        live.run,
        "too late",
    )
    .await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(refused.value()["error"], "run_mismatch");
    assert!(live.adapter.steers().is_empty());
    assert_queue_empty(&client, live.chat).await;
}

async fn assert_queue_empty(client: &Client, chat: ConversationId) {
    let blocks = page(client, chat).await.blocks;
    let queued = blocks.iter().any(|block| {
        matches!(
            block.kind,
            BlockKind::UserText {
                status: CommandStatus::Queued,
                ..
            }
        )
    });

    assert!(!queued, "a refused steer never becomes a queue row");
}

#[tokio::test]
async fn empty_slash_and_attachment_steers_are_rejected_before_storing() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let path = format!("/v1/conversations/{}/commands", live.chat);
    let mut with_file = support::steer::steer_body(CommandId::new_v7(), live.run, "look");
    let mut bad_model = support::steer::steer_body(CommandId::new_v7(), live.run, "x");

    with_file["attachments"] = serde_json::json!([uuid::Uuid::now_v7()]);
    bad_model["settings"]["model"] = serde_json::json!("-rf");

    for body in [
        support::steer::steer_body(CommandId::new_v7(), live.run, "   "),
        support::steer::steer_body(CommandId::new_v7(), live.run, "/compact"),
        with_file,
        bad_model,
    ] {
        let reply = client.post(&path, &body).await;

        assert_eq!(reply.status, 400, "{}", reply.body);
    }

    live.adapter.barriers().release(Point::MidStream);
    assert!(live.adapter.steers().is_empty());
}
