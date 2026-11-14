use markhor_contract::block::{Block, BlockKind};
use markhor_contract::ids::BlockId;

use super::*;

fn tool(id: &str, name: &str, input: &str) -> Block {
    Block {
        block_id: BlockId(format!("tool:r:{id}")),
        ordinal: 1,
        command_id: None,
        run_id: None,
        rewound: None,
        kind: BlockKind::Tool {
            tool_id: id.to_owned(),
            name: name.to_owned(),
            input_preview: input.to_owned(),
            input_blob_id: None,
            is_error: None,
            output_preview: None,
            blob_id: None,
            facts: Default::default(),
            images: Vec::new(),
        },
    }
}

fn summary(blocks: &[Block]) -> String {
    summarize_tools(&blocks.iter().collect::<Vec<_>>())
}

const PATCH_A: &str = r#"{"input":"*** Begin Patch\n*** Update File: a.ts\n@@\n-x\n+y"}"#;

#[test]
fn one_codex_file_change_touching_two_files_counts_both() {
    let change = r#"{"changes":[{"path":"/w/a.rs"},{"path":"/w/b.rs"}]}"#;

    assert_eq!(
        summary(&[tool("1", "fileChange", change)]),
        "Edited 2 files"
    );
}

#[test]
fn two_patches_to_the_same_file_count_one_file() {
    let blocks = [
        tool("1", "apply_patch", PATCH_A),
        tool("2", "apply_patch", PATCH_A),
    ];

    assert_eq!(summary(&blocks), "Edited 1 file");
}

#[test]
fn an_edit_without_a_readable_path_counts_as_an_edit_not_an_invented_file() {
    let blocks = [
        tool("1", "Edit", r#"{"file_path":"a.ts"}"#),
        tool("2", "apply_patch", "{}"),
    ];

    assert_eq!(summary(&blocks), "Edited 1 file, made 1 edit");
}

#[test]
fn every_agents_todo_tool_reads_as_a_todo_update() {
    let blocks: Vec<Block> = ["update_plan", "TodoWrite", "todowrite", "TaskCreate"]
        .iter()
        .enumerate()
        .map(|(n, name)| tool(&n.to_string(), name, "{}"))
        .collect();

    assert_eq!(summary(&blocks), "Updated todos");
}

#[test]
fn commands_reads_searches_and_failures_get_the_zeron_wording() {
    let mut failed = tool("3", "Bash", "{}");

    if let BlockKind::Tool { is_error, .. } = &mut failed.kind {
        *is_error = Some(true);
    }

    let blocks = [
        tool("1", "Bash", "{}"),
        tool("2", "Read", "{}"),
        failed,
        tool("4", "Grep", "{}"),
        tool("5", "Mystery", "{}"),
    ];

    assert_eq!(
        summary(&blocks),
        "Ran 2 commands, read 1 file, searched 1 time, used a tool, 1 failed"
    );
}
