use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::EventEnvelope;
use serde_json::{Value, json};

use super::*;

pub(super) const ENV: &str = "01920000-0000-7000-8000-000000000001";
pub(super) const RUN: &str = "01920000-0000-7000-8000-0000000000a1";
pub(super) const CMD: &str = "01920000-0000-7000-8000-0000000000b1";
pub(super) const CMD2: &str = "01920000-0000-7000-8000-0000000000b2";
pub(super) const CHAT: &str = "01920000-0000-7000-8000-0000000000c1";

pub(super) fn envelope(seq: u64, command: Option<&str>, kind: &str, data: Value) -> EventEnvelope {
    serde_json::from_value(json!({
        "environment_id": ENV, "journal_generation": 1, "seq": seq,
        "conversation_id": CHAT, "run_id": RUN, "command_id": command,
        "at": "2026-10-29T10:00:00Z", "type": kind, "data": data,
    }))
    .unwrap()
}

pub(super) fn accepted(seq: u64, command: &str, kind: &str, text: &str) -> EventEnvelope {
    envelope(
        seq,
        Some(command),
        "command.accepted",
        json!({
            "command_id": command, "conversation_id": CHAT, "kind": kind, "fingerprint": "f",
            "queue_position": 0, "seq": seq, "revision": 1,
            "accepted_at": "2026-10-29T09:59:00Z",
            "settings_snapshot": {"harness": "fake", "model": "m", "cwd": "/"},
            "text": text,
        }),
    )
}

pub(super) fn apply(index: &mut BlockIndex, env: &EventEnvelope) -> Vec<Block> {
    let changed = fold_event(env, index);

    changed.iter().cloned().for_each(|block| {
        index.upsert(block);
    });

    changed
}

pub(super) fn status_of(index: &BlockIndex, command: &str) -> CommandStatus {
    match &index.get(&format!("cmd:{command}")).unwrap().kind {
        BlockKind::UserText { status, .. } => *status,
        _ => unreachable!(),
    }
}

#[test]
fn an_accepted_message_takes_its_send_time_from_the_receipt() {
    let mut index = BlockIndex::default();

    apply(&mut index, &accepted(1, CMD, "queue_next", "hi"));

    let BlockKind::UserText {
        sent_at, status, ..
    } = &index.get(&format!("cmd:{CMD}")).unwrap().kind
    else {
        panic!("user");
    };

    assert_eq!(sent_at.as_deref(), Some("2026-10-29T09:59:00Z"));
    assert_eq!(*status, CommandStatus::Queued);
}

#[test]
fn replaying_an_accepted_event_changes_nothing() {
    let mut index = BlockIndex::default();
    let event = accepted(1, CMD, "queue_next", "hi");

    assert_eq!(apply(&mut index, &event).len(), 1);
    assert!(apply(&mut index, &event).is_empty());
}

#[test]
fn an_accepted_steer_is_a_steering_row_at_the_end_and_delivery_moves_it_last() {
    let mut index = BlockIndex::default();

    apply(&mut index, &accepted(1, CMD, "queue_next", "build it"));
    apply(
        &mut index,
        &envelope(
            2,
            Some(CMD),
            "run.started",
            json!({"native_session_id": "s", "model": "m"}),
        ),
    );
    apply(&mut index, &accepted(3, CMD2, "steer", "use staging"));
    assert_eq!(status_of(&index, CMD2), CommandStatus::Steering);

    apply(
        &mut index,
        &envelope(
            4,
            None,
            "run.text",
            json!({"block_id": "txt:a", "text": "so far"}),
        ),
    );
    apply(
        &mut index,
        &envelope(5, Some(CMD2), "run.steer_delivered", json!({})),
    );

    let order: Vec<&str> = index
        .ordered()
        .map(|block| block.block_id.0.as_str())
        .collect();

    assert_eq!(status_of(&index, CMD2), CommandStatus::Delivered);
    assert_eq!(order.last().copied(), Some(format!("cmd:{CMD2}").as_str()));
}

#[test]
fn a_requeued_steer_waits_as_queued_and_promotion_steers_it_at_the_end() {
    let mut index = BlockIndex::default();

    apply(&mut index, &accepted(1, CMD, "steer", "x"));
    apply(
        &mut index,
        &envelope(
            2,
            Some(CMD),
            "command.requeued",
            json!({"queue_position": 1}),
        ),
    );
    assert_eq!(status_of(&index, CMD), CommandStatus::Queued);
    apply(&mut index, &accepted(3, CMD2, "queue_next", "later"));
    apply(
        &mut index,
        &envelope(4, Some(CMD), "command.promoted", json!({})),
    );
    assert_eq!(status_of(&index, CMD), CommandStatus::Steering);
    assert_eq!(
        index.ordered().last().unwrap().block_id.0,
        format!("cmd:{CMD}")
    );
}

#[test]
fn dispatch_unknown_marks_the_command_and_never_invents_a_run_end() {
    let mut index = BlockIndex::default();

    apply(&mut index, &accepted(1, CMD, "queue_next", "x"));
    apply(
        &mut index,
        &envelope(2, Some(CMD), "run.dispatch_unknown", json!({"reason": "r"})),
    );

    assert_eq!(status_of(&index, CMD), CommandStatus::DispatchUnknown);
    assert!(index.get(&format!("run:{RUN}")).is_none());
}

fn recovery_of(index: &BlockIndex, command: &str) -> Option<String> {
    match &index.get(&format!("cmd:{command}")).unwrap().kind {
        BlockKind::UserText { recovery, .. } => recovery.as_ref().map(|note| note.evidence.clone()),
        _ => unreachable!(),
    }
}

#[test]
fn cancelling_an_unknown_run_keeps_a_note_but_cancelling_a_queued_one_does_not() {
    let mut index = BlockIndex::default();

    apply(&mut index, &accepted(1, CMD, "queue_next", "x"));
    apply(&mut index, &accepted(2, CMD2, "queue_next", "y"));
    apply(
        &mut index,
        &envelope(3, Some(CMD), "run.dispatch_unknown", json!({"reason": "r"})),
    );
    apply(
        &mut index,
        &envelope(
            4,
            Some(CMD),
            "command.resolved",
            json!({"action": "cancel"}),
        ),
    );
    apply(
        &mut index,
        &envelope(
            5,
            Some(CMD2),
            "command.resolved",
            json!({"action": "cancel"}),
        ),
    );

    assert_eq!(status_of(&index, CMD), CommandStatus::Cancelled);
    assert_eq!(
        recovery_of(&index, CMD).as_deref(),
        Some("its run was unknown when you cancelled")
    );
    assert_eq!(recovery_of(&index, CMD2), None);
}
