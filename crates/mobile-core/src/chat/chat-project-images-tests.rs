use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};
use uuid::Uuid;

use super::{Env, project};
use crate::chat::chat_blocks::BlockIndex;
use crate::chat::chat_fold::fold_event;
use crate::chat::chat_rows::RowStore;
use crate::ffi::ffi_records_chat::RowBody;
use markhor_contract::block::{Block, BlockKind};
use markhor_contract::event::EventEnvelope;

fn kept(count: u128) -> Value {
    (0..count)
        .map(|n| {
            json!({
                "attachment_id": Uuid::from_u128(n + 1), "name": format!("{n}.png"),
                "mime": "image/png", "kind": "image", "size": 9,
                "width": null, "height": null, "thumbnail": true,
            })
        })
        .collect()
}

fn event(seq: u64, tool: &str, kind: &str, images: Value) -> EventEnvelope {
    serde_json::from_value(json!({
        "environment_id": Uuid::from_u128(1), "journal_generation": 1, "seq": seq,
        "conversation_id": Uuid::from_u128(2), "run_id": Uuid::from_u128(3), "command_id": null,
        "at": "2026-11-14T10:00:00Z", "type": kind,
        "data": {"tool_id": tool, "name": "Read", "input_preview": "{}", "input_blob_id": null, "is_error": false,
                 "output_preview": "seen", "blob_id": null, "images": images},
    }))
    .unwrap()
}

fn folded(tool: &str, images: u128) -> Block {
    let mut index = BlockIndex::default();

    for (seq, kind, data) in [
        (1, "run.tool_call", json!([])),
        (2, "run.tool_result", kept(images)),
    ] {
        for block in fold_event(&event(seq, tool, kind, data), &index) {
            index.upsert(block);
        }
    }

    index
        .get(&format!("tool:{}:{tool}", Uuid::from_u128(3)))
        .unwrap()
        .clone()
}

fn group(blocks: &[Block]) -> RowBody {
    let (mut streams, retried, mut store) = (HashMap::new(), HashSet::new(), RowStore::default());
    let mut env = Env {
        chat: "c",
        streaming: None,
        streams: &mut streams,
        retried: &retried,
        rows: &mut store,
    };

    project(blocks.iter(), &mut env).remove(0).body
}

#[test]
fn a_tool_result_keeps_its_images_on_the_block() {
    let BlockKind::Tool { images, .. } = folded("t1", 2).kind else {
        panic!("tool block");
    };

    assert_eq!(images.len(), 2);
}

#[test]
fn a_step_without_images_has_none() {
    let BlockKind::Tool { images, .. } = folded("t1", 0).kind else {
        panic!("tool block");
    };

    assert!(images.is_empty());
}

#[test]
fn the_line_and_the_group_carry_three_and_count_the_rest() {
    let RowBody::ToolGroup { tools, images, .. } = group(&[folded("t1", 5)]) else {
        panic!("group");
    };

    assert_eq!(tools[0].images.shown.len(), 3);
    assert_eq!(tools[0].images.more, 2);
    assert_eq!(tools[0].images.shown[0].name, "0.png");
    assert!(tools[0].images.shown[0].is_image);
    assert_eq!((images.shown.len(), images.more), (3, 2));
}

#[test]
fn a_group_without_images_has_an_empty_set() {
    let RowBody::ToolGroup { images, .. } = group(&[folded("t1", 0)]) else {
        panic!("group");
    };

    assert!(images.shown.is_empty());
    assert_eq!(images.more, 0);
}
