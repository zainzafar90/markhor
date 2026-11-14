use std::collections::{HashMap, HashSet};

use markhor_contract::block::{Block, BlockKind};
use markhor_contract::event::RunEndStatus;
use markhor_contract::ids::{BlockId, RunId};
use uuid::Uuid;

use super::{Env, project};
use crate::chat::chat_rows::RowStore;
use crate::ffi::ffi_records_chat::RowBody;
use crate::ffi::ffi_records_step::ToolStatus;

const RUN: RunId = RunId(Uuid::from_u128(1));

fn block(n: u64, kind: BlockKind) -> Block {
    Block {
        block_id: BlockId(format!("b{n}")),
        ordinal: n,
        command_id: None,
        run_id: Some(RUN),
        rewound: None,
        kind,
    }
}

fn command(n: u64, failed: bool) -> Block {
    block(
        n,
        BlockKind::Tool {
            tool_id: format!("t{n}"),
            name: "Bash".to_owned(),
            input_preview: r#"{"command":"ls"}"#.to_owned(),
            input_blob_id: None,
            is_error: Some(failed),
            output_preview: Some("ok".to_owned()),
            blob_id: None,
            facts: Default::default(),
            images: Vec::new(),
        },
    )
}

fn thought(n: u64) -> Block {
    block(
        n,
        BlockKind::Reasoning {
            text: format!("Thinking about step {n}"),
        },
    )
}

fn text(n: u64) -> Block {
    block(
        n,
        BlockKind::AssistantText {
            text: "Done so far.".to_owned(),
        },
    )
}

fn finished(n: u64) -> Block {
    block(
        n,
        BlockKind::RunStatus {
            status: RunEndStatus::Completed,
            error: None,
            reason: None,
            account: None,
            started_at: None,
            ended_at: None,
        },
    )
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

fn titles(found: &[RowBody]) -> Vec<String> {
    found
        .iter()
        .filter_map(|row| match row {
            RowBody::ToolGroup { title, .. } => Some(title.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn thinking_between_commands_folds_into_one_group_in_order() {
    let blocks = [
        command(1, false),
        thought(2),
        command(3, false),
        thought(4),
        command(5, false),
        finished(6),
    ];
    let found = rows(&blocks);

    assert_eq!(titles(&found), ["Ran 3 commands"]);

    let RowBody::ToolGroup { tools, .. } = &found[0] else {
        panic!("group");
    };

    assert_eq!(
        tools
            .iter()
            .map(|line| line.name.as_str())
            .collect::<Vec<_>>(),
        ["Bash", "Thinking", "Bash", "Thinking", "Bash"]
    );
}

#[test]
fn text_between_commands_still_splits_the_groups() {
    let blocks = [
        command(1, false),
        thought(2),
        text(3),
        command(4, false),
        finished(5),
    ];

    assert_eq!(titles(&rows(&blocks)), ["Ran 1 command", "Ran 1 command"]);
}

#[test]
fn a_turn_of_only_thinking_is_one_collapsed_row() {
    let many = rows(&[thought(1), thought(2), finished(3)]);
    let one = rows(&[thought(1), finished(2)]);

    assert_eq!(titles(&many), ["Thought 2 times"]);
    assert!(matches!(one[0], RowBody::Reasoning { .. }));
}

#[test]
fn a_failed_step_inside_marks_the_group_failed() {
    let blocks = [command(1, false), thought(2), command(3, true), finished(4)];
    let found = rows(&blocks);
    let RowBody::ToolGroup { tools, .. } = &found[0] else {
        panic!("group");
    };

    assert_eq!(titles(&found), ["Ran 2 commands, 1 failed"]);
    assert!(tools.iter().any(|line| line.status == ToolStatus::Failed));
}

#[test]
fn a_running_turn_keeps_thinking_as_its_own_rows() {
    let blocks = [command(1, false), thought(2), command(3, false)];
    let found = rows(&blocks);

    assert_eq!(found.len(), 3);
    assert!(matches!(found[1], RowBody::Reasoning { .. }));
}
