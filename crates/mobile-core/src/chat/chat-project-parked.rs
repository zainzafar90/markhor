use markhor_contract::block::{Block, BlockKind};

use crate::chat::chat_tools::{Call, summarize_calls};
use crate::ffi::ffi_records_chat::RowBody;
use crate::ffi::ffi_records_step::{StepImages, ToolLine, ToolStatus};

/* server writes "Used <Name>: <detail>" */
pub fn parse_parked(text: &str) -> Option<(&str, &str)> {
    let rest = text.strip_prefix("Used ")?;
    let (name, detail) = match rest.split_once(": ") {
        Some((name, detail)) => (name, detail),
        None => (rest, ""),
    };

    if name.is_empty() || name.contains(char::is_whitespace) || name.contains(':') {
        return None;
    }

    Some((name, detail))
}

pub fn parked_call(block: &Block) -> Option<(&str, &str)> {
    match &block.kind {
        BlockKind::Notice { text } => parse_parked(text),
        _ => None,
    }
}

fn line(block: &Block, name: &str, detail: &str) -> ToolLine {
    ToolLine {
        key: block.block_id.0.clone(),
        name: name.to_owned(),
        summary: detail.to_owned(),
        status: ToolStatus::Done,
        has_output: false,
        images: StepImages::default(),
        edits: Vec::new(),
    }
}

pub fn parked_body(members: &[&Block]) -> RowBody {
    let calls: Vec<(&Block, &str, &str)> = members
        .iter()
        .filter_map(|block| parked_call(block).map(|(name, detail)| (*block, name, detail)))
        .collect();
    let counted: Vec<Call> = calls
        .iter()
        .map(|(_, name, detail)| Call {
            name,
            input: detail,
            failed: false,
        })
        .collect();

    RowBody::ToolGroup {
        title: summarize_calls(&counted, 0),
        tools: calls
            .iter()
            .map(|(block, name, detail)| line(block, name, detail))
            .collect(),
        running: false,
        images: StepImages::default(),
    }
}

#[cfg(test)]
#[path = "chat-project-parked-tests.rs"]
mod tests;
