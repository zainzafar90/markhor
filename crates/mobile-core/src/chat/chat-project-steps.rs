use std::collections::HashSet;

use markhor_contract::block::{Block, BlockKind};
use markhor_contract::ids::RunId;

use crate::chat::chat_project_rows::first_line;
use crate::ffi::ffi_records_step::{StepImages, ToolLine, ToolStatus};

/* a run with a status block is finished */
pub fn ended_runs(blocks: &[&Block]) -> HashSet<RunId> {
    blocks
        .iter()
        .filter(|block| matches!(block.kind, BlockKind::RunStatus { .. }))
        .filter_map(|block| block.run_id)
        .collect()
}

/* thinking folds only after its run ends */
pub fn folds(block: &Block, ended: &HashSet<RunId>) -> bool {
    match block.kind {
        BlockKind::Tool { .. } => true,
        BlockKind::Reasoning { .. } => block.run_id.is_some_and(|run| ended.contains(&run)),
        _ => false,
    }
}

pub fn lone_thought<'a>(members: &[&'a Block]) -> Option<&'a Block> {
    match members {
        [only] if matches!(only.kind, BlockKind::Reasoning { .. }) => Some(only),
        _ => None,
    }
}

pub fn thought_line(block: &Block) -> Option<ToolLine> {
    let BlockKind::Reasoning { text } = &block.kind else {
        return None;
    };

    Some(ToolLine {
        key: block.block_id.0.clone(),
        name: "Thinking".to_owned(),
        summary: first_line(text),
        status: ToolStatus::Done,
        has_output: true,
        images: StepImages::default(),
        edits: Vec::new(),
    })
}
