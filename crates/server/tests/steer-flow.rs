#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Point;
use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use support::flow::{for_command, journal, page, send_new, wait_status};
use support::steer::{live_turn, steer};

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
