use std::collections::{HashMap, HashSet};

use markhor_contract::block::{Block, BlockKind};
use markhor_contract::event::EventEnvelope;
use markhor_contract::ids::{BlockId, RunId};
use serde_json::json;
use uuid::Uuid;

use super::{Env, project};
use crate::chat::chat_blocks::BlockIndex;
use crate::chat::chat_fold::fold_event;
use crate::chat::chat_rows::RowStore;
use crate::ffi::ffi_records_chat::RowBody;
use crate::ffi::ffi_records_step::ToolStatus;

fn burst(n: u128) -> RunId {
    RunId(Uuid::from_u128(n))
}

fn step(run: RunId, tool: &str, is_error: Option<bool>) -> Block {
    Block {
        block_id: BlockId(format!("tool:{run}:{tool}")),
        ordinal: 1,
        command_id: None,
        run_id: Some(run),
        rewound: None,
        kind: BlockKind::Tool {
            tool_id: tool.to_owned(),
            name: "Read".to_owned(),
            input_preview: r#"{"file_path":"/tmp/a.png"}"#.to_owned(),
            input_blob_id: None,
            is_error,
            output_preview: is_error.map(|_| "seen".to_owned()),
            blob_id: None,
            facts: Default::default(),
            images: Vec::new(),
        },
    }
}

fn rows(blocks: &[Block]) -> Vec<RowBody> {
    let (mut streams, retried, mut store) = (HashMap::new(), HashSet::new(), RowStore::default());
    let mut env = Env {
        chat: "c",
        streaming: None,
        streams: &mut streams,
        retried: &retried,
        rows: &mut store,
    };

    project(blocks.iter(), &mut env)
        .into_iter()
        .map(|row| row.body)
        .collect()
}

fn group_sizes(found: &[RowBody]) -> Vec<usize> {
    found
        .iter()
        .map(|row| match row {
            RowBody::ToolGroup { tools, .. } => tools.len(),
            _ => 0,
        })
        .collect()
}

#[test]
fn steps_of_one_burst_group_and_the_next_burst_starts_its_own() {
    let (first, second) = (burst(1), burst(2));
    let blocks = [
        step(first, "t1", Some(false)),
        step(first, "t2", Some(true)),
        step(second, "t1", None),
    ];
    let found = rows(&blocks);

    assert_eq!(group_sizes(&found), [2, 1]);
    assert!(
        matches!(&found[1], RowBody::ToolGroup { running: true, tools, .. }
        if tools[0].status == ToolStatus::Running)
    );
}

#[test]
fn a_burst_tool_call_without_a_command_folds_into_a_tool_block() {
    let run = burst(7);
    let envelope: EventEnvelope = serde_json::from_value(json!({
        "environment_id": Uuid::from_u128(1), "journal_generation": 1, "seq": 3,
        "conversation_id": Uuid::from_u128(2), "run_id": run, "command_id": null,
        "at": "2026-11-14T10:00:00Z", "type": "run.tool_call",
        "data": {"tool_id": "t1", "name": "Read", "input_preview": "{}", "input_blob_id": null},
    }))
    .unwrap();
    let [block] = fold_event(&envelope, &BlockIndex::default())
        .try_into()
        .unwrap();

    assert_eq!(block.block_id.0, format!("tool:{run}:t1"));
    assert_eq!((block.run_id, block.command_id), (Some(run), None));
    assert!(matches!(block.kind, BlockKind::Tool { ref name, .. } if name == "Read"));
}
