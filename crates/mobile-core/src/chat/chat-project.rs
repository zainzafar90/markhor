use crate::artifacts::artifacts_edits::edit_paths;
use crate::chat::chat_project_bits::view;
use crate::chat::chat_project_parked::{parked_body, parked_call};
use crate::chat::chat_project_rows::single;
use crate::chat::chat_project_steps::{ended_runs, folds, lone_thought, thought_line};
use std::collections::{HashMap, HashSet};

use markhor_contract::block::{Block, BlockKind};

use crate::chat::chat_rows::RowStore;
use crate::chat::chat_tools::summarize_tools;
use crate::ffi::ffi_records_chat::RowBody;
use crate::ffi::ffi_records_step::{StepImages, ToolLine, ToolStatus};
use crate::rich::rich_stream::RichStream;
use crate::show::show_row::show_body;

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
        images,
        facts,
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
        images: StepImages::of(images.iter().map(view).collect()),
        edits: edit_paths(facts, *is_error != Some(true)),
    })
}

fn group(members: &[&Block]) -> Projected {
    let tools: Vec<ToolLine> = members
        .iter()
        .filter_map(|block| tool_line(block).or_else(|| thought_line(block)))
        .collect();

    let images = StepImages::merged(tools.iter().map(|line| &line.images));

    folded(
        members,
        RowBody::ToolGroup {
            title: summarize_tools(members),
            running: tools.iter().any(|line| line.status == ToolStatus::Running),
            tools,
            images,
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

fn flush_tools(rows: &mut Vec<Projected>, tools: &mut Vec<&Block>, env: &mut Env) {
    if let Some(thought) = lone_thought(tools)
        && let Some(body) = single(thought, env)
    {
        rows.push(Projected {
            key: thought.block_id.0.clone(),
            body,
            members: vec![thought.block_id.0.clone()],
        });
    } else if !tools.is_empty() {
        rows.push(group(tools));
    }

    tools.clear();
}

/* parked "Used" lines fold like tool calls */
fn flush_parked(rows: &mut Vec<Projected>, parked: &mut Vec<&Block>) {
    if !parked.is_empty() {
        rows.push(folded(parked, parked_body(parked)));
        parked.clear();
    }
}

pub fn project<'a>(blocks: impl Iterator<Item = &'a Block>, env: &mut Env) -> Vec<Projected> {
    let blocks: Vec<&Block> = blocks.collect();
    let ended = ended_runs(&blocks);
    let mut rows = Vec::new();
    let (mut tools, mut parked): (Vec<&Block>, Vec<&Block>) = (Vec::new(), Vec::new());

    for block in blocks.into_iter().filter(|block| block.rewound.is_none()) {
        if let Some(body) = show_body(block) {
            flush_tools(&mut rows, &mut tools, env);
            flush_parked(&mut rows, &mut parked);
            rows.push(Projected {
                key: block.block_id.0.clone(),
                body,
                members: vec![block.block_id.0.clone()],
            });
            continue;
        }

        if folds(block, &ended) {
            flush_parked(&mut rows, &mut parked);

            /* two self-started bursts never merge */
            if tools
                .first()
                .is_some_and(|head| head.run_id != block.run_id)
            {
                flush_tools(&mut rows, &mut tools, env);
            }

            tools.push(block);
            continue;
        }

        if parked_call(block).is_some() {
            flush_tools(&mut rows, &mut tools, env);
            parked.push(block);
            continue;
        }

        flush_tools(&mut rows, &mut tools, env);
        flush_parked(&mut rows, &mut parked);

        if let Some(body) = single(block, env) {
            rows.push(Projected {
                key: block.block_id.0.clone(),
                body,
                members: vec![block.block_id.0.clone()],
            });
        }
    }

    flush_tools(&mut rows, &mut tools, env);
    flush_parked(&mut rows, &mut parked);

    rows
}

#[cfg(test)]
#[path = "chat-project-burst-tests.rs"]
mod burst_tests;

#[cfg(test)]
#[path = "chat-project-images-tests.rs"]
mod image_tests;

#[cfg(test)]
#[path = "chat-project-thinking-tests.rs"]
mod thinking_tests;
