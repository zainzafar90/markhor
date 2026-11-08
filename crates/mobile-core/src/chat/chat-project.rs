use crate::chat::chat_project_rows::single;
use std::collections::{HashMap, HashSet};

use markhor_contract::block::{Block, BlockKind};

use crate::chat::chat_rows::RowStore;
use crate::chat::chat_tools::summarize_tools;
use crate::ffi::ffi_records_chat::{RowBody, ToolLine, ToolStatus};
use crate::rich::rich_stream::RichStream;

pub struct Projected {
    pub key: String,
    pub body: RowBody,
    pub members: Vec<String>,
}

pub struct Env<'a> {
    pub chat: &'a str,
    /* the assistant block still receiving text */
    pub streaming: Option<&'a str>,
    pub streams: &'a mut HashMap<String, RichStream>,
    pub retried: &'a HashSet<String>,
    pub rows: &'a mut RowStore,
}

fn tool_line(block: &Block) -> Option<ToolLine> {
    let BlockKind::Tool {
        name,
        input_preview,
        is_error,
        output_preview,
        blob_id,
        ..
    } = &block.kind
    else {
        return None;
    };
    let status = match (is_error, output_preview) {
        (Some(true), _) => ToolStatus::Failed,
        (_, Some(_)) => ToolStatus::Done,
        _ => ToolStatus::Running,
    };

    Some(ToolLine {
        key: block.block_id.0.clone(),
        name: crate::chat::chat_tool_line::tool_display_name(name),
        summary: crate::chat::chat_tool_line::line_summary(input_preview),
        status,
        has_output: blob_id.is_some()
            || output_preview
                .as_deref()
                .is_some_and(|text| !text.is_empty()),
    })
}

fn group(members: &[&Block]) -> Projected {
    let tools: Vec<ToolLine> = members
        .iter()
        .filter_map(|block| tool_line(block))
        .collect();

    Projected {
        key: format!("grp:{}", members[0].block_id.0),
        body: RowBody::ToolGroup {
            title: summarize_tools(members),
            running: tools.iter().any(|line| line.status == ToolStatus::Running),
            tools,
        },
        members: members
            .iter()
            .map(|block| block.block_id.0.clone())
            .collect(),
    }
}

pub fn project<'a>(blocks: impl Iterator<Item = &'a Block>, env: &mut Env) -> Vec<Projected> {
    let mut rows = Vec::new();
    let mut tools: Vec<&Block> = Vec::new();

    for block in blocks.filter(|block| block.rewound.is_none()) {
        if matches!(block.kind, BlockKind::Tool { .. }) {
            tools.push(block);
            continue;
        }

        if !tools.is_empty() {
            rows.push(group(&tools));
            tools.clear();
        }

        if let Some(body) = single(block, env) {
            rows.push(Projected {
                key: block.block_id.0.clone(),
                body,
                members: vec![block.block_id.0.clone()],
            });
        }
    }

    if !tools.is_empty() {
        rows.push(group(&tools));
    }

    rows
}
