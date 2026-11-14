use crate::chat::chat_project_parked::{parked_body, parked_call};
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

    folded(
        members,
        RowBody::ToolGroup {
            title: summarize_tools(members),
            running: tools.iter().any(|line| line.status == ToolStatus::Running),
            tools,
        },
    )
}

fn folded(members: &[&Block], body: RowBody) -> Projected {
    Projected {
        key: format!("grp:{}", members[0].block_id.0),
        body,
        members: members
            .iter()
            .map(|block| block.block_id.0.clone())
            .collect(),
    }
}

fn flush_tools(rows: &mut Vec<Projected>, tools: &mut Vec<&Block>) {
    if !tools.is_empty() {
        rows.push(group(tools));
        tools.clear();
    }
}

/* parked "Used" lines fold like tool calls */
fn flush_parked(rows: &mut Vec<Projected>, parked: &mut Vec<&Block>) {
    if !parked.is_empty() {
        rows.push(folded(parked, parked_body(parked)));
        parked.clear();
    }
}

pub fn project<'a>(blocks: impl Iterator<Item = &'a Block>, env: &mut Env) -> Vec<Projected> {
    let mut rows = Vec::new();
    let (mut tools, mut parked): (Vec<&Block>, Vec<&Block>) = (Vec::new(), Vec::new());

    for block in blocks.filter(|block| block.rewound.is_none()) {
        if matches!(block.kind, BlockKind::Tool { .. }) {
            flush_parked(&mut rows, &mut parked);

            /* two self-started bursts never merge */
            if tools
                .first()
                .is_some_and(|head| head.run_id != block.run_id)
            {
                flush_tools(&mut rows, &mut tools);
            }

            tools.push(block);
            continue;
        }

        if parked_call(block).is_some() {
            flush_tools(&mut rows, &mut tools);
            parked.push(block);
            continue;
        }

        flush_tools(&mut rows, &mut tools);
        flush_parked(&mut rows, &mut parked);

        if let Some(body) = single(block, env) {
            rows.push(Projected {
                key: block.block_id.0.clone(),
                body,
                members: vec![block.block_id.0.clone()],
            });
        }
    }

    flush_tools(&mut rows, &mut tools);
    flush_parked(&mut rows, &mut parked);

    rows
}

#[cfg(test)]
#[path = "chat-project-burst-tests.rs"]
mod burst_tests;
