use std::collections::HashMap;

use zenro_contract::attachment::{AttachmentKind, AttachmentRef};
use zenro_contract::block::{Block, BlockKind};
use zenro_contract::command::CommandStatus;
use zenro_contract::share::{ShareItem, ShareRequest};

use crate::op_error::OpError;
use crate::share::options::check_request;
use crate::share::time::local_time;
use crate::share::tool_line::{ToolStep, tool_line};

const MAX_OUTPUT_CHARS: usize = 2_000;
const MAX_ERROR_CHARS: usize = 300;

pub struct Meta {
    pub agent: String,
    pub model: String,
}

/* what the blocks cannot say themselves */
pub struct Facts {
    pub cwd: String,
    /* imported messages have no receipt */
    pub fallback: Meta,
    /* command id to the agent that answered it */
    pub metas: HashMap<String, Meta>,
}

fn is_user(block: &Block) -> bool {
    matches!(block.kind, BlockKind::UserText { .. })
}

/* hidden: rewound, unsent, and decisions */
fn is_visible(block: &Block) -> bool {
    if block.rewound.is_some() {
        return false;
    }

    match &block.kind {
        BlockKind::UserText { status, .. } => !matches!(
            status,
            CommandStatus::Queued | CommandStatus::Cancelled | CommandStatus::Steering
        ),
        BlockKind::Approval { .. } | BlockKind::Question { .. } => false,
        _ => true,
    }
}

/* whole turns: the last one runs to the next user message */
fn selected<'a>(blocks: &'a [Block], request: &ShareRequest) -> Vec<&'a Block> {
    let visible: Vec<&Block> = blocks.iter().filter(|block| is_visible(block)).collect();
    let end = request.to_ordinal.and_then(|to| {
        visible
            .iter()
            .find(|block| is_user(block) && block.ordinal > to)
            .map(|block| block.ordinal)
    });

    visible
        .into_iter()
        .filter(|block| block.ordinal >= request.from_ordinal.unwrap_or(0))
        .filter(|block| end.is_none_or(|end| block.ordinal < end))
        .collect()
}

fn cut(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }

    let kept: String = text.chars().take(limit - 1).collect();

    format!("{kept}…")
}

fn image_names(attachments: &[AttachmentRef]) -> Vec<String> {
    attachments
        .iter()
        .filter(|file| file.kind == AttachmentKind::Image)
        .map(|file| file.name.clone())
        .collect()
}

fn tool_item(block: &Block, facts: &Facts, request: &ShareRequest) -> Option<ShareItem> {
    let BlockKind::Tool {
        name,
        input_preview,
        is_error,
        output_preview,
        ..
    } = &block.kind
    else {
        return None;
    };

    let step = ToolStep {
        name: name.clone(),
        input_preview: input_preview.clone(),
        is_error: *is_error,
        output_preview: output_preview.clone(),
    };
    let output = output_preview
        .as_deref()
        .filter(|text| request.include.tool_output && !text.trim().is_empty())
        .map(|text| cut(text, MAX_OUTPUT_CHARS));

    Some(ShareItem::Tool {
        line: tool_line(&step, &facts.cwd),
        output,
    })
}

/* None: the block does not belong in a shared file */
fn answer_item(block: &Block, facts: &Facts, request: &ShareRequest) -> Option<ShareItem> {
    let include = request.include;

    match &block.kind {
        BlockKind::AssistantText { text } if !text.trim().is_empty() => {
            Some(ShareItem::Reply { text: text.clone() })
        }
        BlockKind::Reasoning { text } if include.thinking && !text.trim().is_empty() => {
            Some(ShareItem::Thinking { text: text.clone() })
        }
        BlockKind::Tool { .. } if include.tools => tool_item(block, facts, request),
        _ => None,
    }
}

fn notice_item(block: &Block) -> Option<ShareItem> {
    let text = match &block.kind {
        BlockKind::Notice { text } => text.clone(),
        BlockKind::Compaction { .. } => "Context compacted".to_owned(),
        BlockKind::ForkSeam { source_title, .. } => format!("Forked from {source_title}"),
        BlockKind::RunStatus {
            error: Some(error), ..
        } => format!("Run failed: {}", cut(error, MAX_ERROR_CHARS)),
        _ => return None,
    };

    Some(ShareItem::Notice { text })
}

fn user_item(block: &Block, request: &ShareRequest) -> Result<Option<ShareItem>, OpError> {
    let BlockKind::UserText {
        text,
        sent_at,
        bookmarked,
        attachments,
        ..
    } = &block.kind
    else {
        return Ok(None);
    };
    let time = sent_at
        .as_deref()
        .map(|stamp| local_time(stamp, request.utc_offset_minutes))
        .transpose()?;

    Ok(Some(ShareItem::User {
        time,
        text: text.clone(),
        starred: request.include.bookmarks && *bookmarked,
        attachments: if request.include.images {
            image_names(attachments)
        } else {
            Vec::new()
        },
    }))
}

fn agent_of(block: &Block, facts: &Facts) -> ShareItem {
    let meta = block
        .command_id
        .and_then(|id| facts.metas.get(&id.to_string()))
        .unwrap_or(&facts.fallback);

    ShareItem::Agent {
        agent: meta.agent.clone(),
        model: meta.model.clone(),
    }
}

pub fn build_items(
    blocks: &[Block],
    facts: &Facts,
    request: &ShareRequest,
) -> Result<Vec<ShareItem>, OpError> {
    check_request(request)?;

    let mut items = Vec::new();
    let mut header: Option<ShareItem> = None;

    for block in selected(blocks, request) {
        if let Some(user) = user_item(block, request)? {
            header = Some(agent_of(block, facts));
            items.push(user);
        } else if let Some(answer) = answer_item(block, facts, request) {
            items.extend(header.take());
            items.push(answer);
        } else if let Some(notice) = notice_item(block) {
            items.push(notice);
        }
    }

    Ok(items)
}

#[cfg(test)]
#[path = "share-items-tests.rs"]
mod tests;
