use crate::chat::chat_fold_ask::fold_ask;
use markhor_contract::block::{Block, BlockKind, run_status_block_id, tool_block_id};
use markhor_contract::event::{Event, EventEnvelope};
use markhor_contract::ids::BlockId;

use crate::chat::chat_blocks::BlockIndex;
use crate::chat::chat_fold::placed;

fn text_delta(
    env: &EventEnvelope,
    index: &BlockIndex,
    id: &BlockId,
    text: &str,
    reasoning: bool,
) -> Vec<Block> {
    if let Some(existing) = index.get(&id.0) {
        let mut block = existing.clone();

        match &mut block.kind {
            BlockKind::AssistantText { text: own } | BlockKind::Reasoning { text: own } => {
                own.push_str(text);

                return vec![block];
            }
            _ => {}
        }
    }

    let kind = if reasoning {
        BlockKind::Reasoning {
            text: text.to_owned(),
        }
    } else {
        BlockKind::AssistantText {
            text: text.to_owned(),
        }
    };

    vec![placed(env, index, id.clone(), kind)]
}

fn tool(
    env: &EventEnvelope,
    index: &BlockIndex,
    id: BlockId,
    update: impl Fn(&mut BlockKind),
) -> Vec<Block> {
    if let Some(existing) = index.get(&id.0) {
        let mut block = existing.clone();

        if matches!(block.kind, BlockKind::Tool { .. }) {
            update(&mut block.kind);

            return vec![block];
        }
    }

    let mut kind = BlockKind::Tool {
        tool_id: String::new(),
        name: String::new(),
        input_preview: String::new(),
        input_blob_id: None,
        is_error: None,
        output_preview: None,
        blob_id: None,
        facts: Default::default(),
        images: Vec::new(),
    };

    update(&mut kind);

    vec![placed(env, index, id, kind)]
}

pub fn once(env: &EventEnvelope, index: &BlockIndex, id: &BlockId, kind: BlockKind) -> Vec<Block> {
    if index.get(&id.0).is_some() {
        return Vec::new();
    }

    vec![placed(env, index, id.clone(), kind)]
}

pub fn patched(
    index: &BlockIndex,
    id: &BlockId,
    edit: impl Fn(&mut BlockKind) -> bool,
) -> Vec<Block> {
    let Some(mut block) = index.get(&id.0).cloned() else {
        return Vec::new();
    };

    if edit(&mut block.kind) {
        vec![block]
    } else {
        Vec::new()
    }
}

pub fn fold_run(env: &EventEnvelope, index: &BlockIndex) -> Vec<Block> {
    let run = env.run_id;

    match &env.event {
        Event::RunText { block_id, text } => text_delta(env, index, block_id, text, false),
        Event::RunReasoning { block_id, text } => text_delta(env, index, block_id, text, true),
        Event::RunToolCall(call) => {
            let Some(run) = run else {
                return Vec::new();
            };
            let id = tool_block_id(run, &call.tool_id);

            tool(env, index, id, |kind| {
                if let BlockKind::Tool {
                    tool_id,
                    name,
                    input_preview,
                    input_blob_id,
                    facts,
                    ..
                } = kind
                {
                    tool_id.clone_from(&call.tool_id);
                    name.clone_from(&call.name);
                    input_preview.clone_from(&call.input_preview);
                    input_blob_id.clone_from(&call.input_blob_id);
                    facts.clone_from(&call.facts);
                }
            })
        }
        Event::RunToolResult(result) => {
            let Some(run) = run else {
                return Vec::new();
            };
            let id = tool_block_id(run, &result.tool_id);

            tool(env, index, id, |kind| {
                if let BlockKind::Tool {
                    tool_id,
                    is_error,
                    output_preview,
                    blob_id,
                    images,
                    ..
                } = kind
                {
                    tool_id.clone_from(&result.tool_id);
                    *is_error = Some(result.is_error);
                    *output_preview = Some(result.output_preview.clone());
                    blob_id.clone_from(&result.blob_id);
                    images.clone_from(&result.images);
                }
            })
        }
        Event::RunEnded {
            status,
            error,
            reason,
            account,
        } => {
            let Some(run) = run else {
                return Vec::new();
            };
            let id = run_status_block_id(run);
            let kind = BlockKind::RunStatus {
                status: *status,
                error: error.clone(),
                reason: *reason,
                account: *account,
                started_at: None,
                ended_at: None,
            };

            once(env, index, &id, kind)
        }
        Event::RunNotice { block_id, text, .. } => once(
            env,
            index,
            block_id,
            BlockKind::Notice { text: text.clone() },
        ),
        _ => fold_ask(env, index, run),
    }
}
