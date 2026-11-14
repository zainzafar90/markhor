use markhor_contract::block::{Block, BlockKind};
use serde_json::{Map, Value};

use crate::ffi::ffi_records_show::{FileCardFile, FileCardKind};
use crate::show::show_limits::{
    MAX_CAPTION, MAX_FILES, MAX_QUESTION, MAX_RECAP, MAX_REPLIES, MAX_REPLY, bounded_text,
    is_relative_path,
};

pub const SHOW_FILE_TOOL: &str = "mcp__markhor__show_file";
pub const NEXT_STEP_TOOL: &str = "mcp__markhor__next_step";

const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowFile {
    pub files: Vec<FileCardFile>,
    pub caption: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NextStep {
    pub recap: String,
    pub question: Option<String>,
    pub replies: Vec<String>,
}

/* cut or failed output is untrusted */
fn output_json(block: &Block, tool: &str) -> Option<Map<String, Value>> {
    let BlockKind::Tool {
        name,
        is_error,
        output_preview,
        blob_id,
        ..
    } = &block.kind
    else {
        return None;
    };

    if name != tool || *is_error == Some(true) || blob_id.is_some() {
        return None;
    }

    match serde_json::from_str(output_preview.as_deref()?) {
        Ok(Value::Object(map)) => Some(map),
        _ => None,
    }
}

fn read_file(value: &Value) -> Option<FileCardFile> {
    let path = value.get("path")?.as_str()?;
    let size = value
        .get("size")?
        .as_u64()
        .filter(|n| *n <= MAX_SAFE_INTEGER)?;
    let kind = match value.get("kind")?.as_str()? {
        "image" => FileCardKind::Image,
        "file" => FileCardKind::File,
        _ => return None,
    };

    is_relative_path(path).then(|| FileCardFile {
        path: path.to_owned(),
        name: path.rsplit('/').next().unwrap_or(path).to_owned(),
        size,
        kind,
    })
}

/* Err: bad text or over the limit; Ok(None): absent */
fn optional_text(value: Option<&Value>, max: usize) -> Result<Option<String>, ()> {
    match value {
        None => Ok(None),
        Some(Value::String(text)) => bounded_text(text, max).map(Some).ok_or(()),
        Some(_) => Err(()),
    }
}

pub fn read_show_file(block: &Block) -> Option<ShowFile> {
    let json = output_json(block, SHOW_FILE_TOOL)?;
    let list = json.get("files")?.as_array()?;
    let caption = optional_text(json.get("caption"), MAX_CAPTION).ok()?;

    if list.is_empty() || list.len() > MAX_FILES {
        return None;
    }

    let files = list.iter().map(read_file).collect::<Option<Vec<_>>>()?;

    Some(ShowFile { files, caption })
}

fn read_replies(value: Option<&Value>) -> Option<Vec<String>> {
    let Some(value) = value else {
        return Some(Vec::new());
    };
    let list = value.as_array().filter(|list| list.len() <= MAX_REPLIES)?;

    list.iter()
        .map(|item| bounded_text(item.as_str()?, MAX_REPLY))
        .collect()
}

pub fn read_next_step(block: &Block) -> Option<NextStep> {
    let json = output_json(block, NEXT_STEP_TOOL)?;
    let recap = bounded_text(json.get("recap")?.as_str()?, MAX_RECAP)?;
    let question = optional_text(json.get("question"), MAX_QUESTION).ok()?;
    let replies = read_replies(json.get("replies"))?;

    if !replies.is_empty() && question.is_none() {
        return None;
    }

    Some(NextStep {
        recap,
        question,
        replies,
    })
}
