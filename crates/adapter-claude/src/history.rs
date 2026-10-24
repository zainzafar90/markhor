use serde::Deserialize;
use serde_json::Value;

use crate::timestamp::unix_millis;
use crate::wire::MessageBody;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub at: Option<i64>,
    pub kind: EntryKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    User {
        text: Option<String>,
        answered: Vec<String>,
    },
    Assistant {
        text: String,
        tool_uses: Vec<String>,
        stop_reason: Option<String>,
    },
    Other,
}

#[derive(Debug, Default, Deserialize)]
struct Line {
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    timestamp: Option<String>,
    #[serde(rename = "isSidechain", default)]
    sidechain: Option<bool>,
    #[serde(rename = "isMeta", default)]
    meta: Option<bool>,
    #[serde(default)]
    message: Message,
}

#[derive(Debug, Default, Deserialize)]
struct Message {
    #[serde(flatten)]
    body: MessageBody,
    #[serde(default)]
    stop_reason: Option<String>,
}

/* None means the line is unparseable */
pub fn parse_entry(line: &str) -> Option<Entry> {
    let line: Line = serde_json::from_str(line).ok()?;
    let at = line.timestamp.as_deref().and_then(unix_millis);

    let ours = line.sidechain != Some(true) && line.meta != Some(true);

    let kind = match line.kind.as_str() {
        "user" if ours => user_entry(&line.message.body),
        "assistant" if ours => assistant_entry(line.message),
        _ => EntryKind::Other,
    };

    Some(Entry { at, kind })
}

fn user_entry(body: &MessageBody) -> EntryKind {
    if let Value::String(text) = &body.content {
        return EntryKind::User {
            text: Some(text.clone()),
            answered: Vec::new(),
        };
    }

    let blocks = body.blocks();

    let texts: Vec<&str> = blocks
        .iter()
        .filter(|block| block.kind == "text")
        .map(|block| block.text.as_str())
        .collect();

    let answered = blocks
        .iter()
        .filter(|block| block.kind == "tool_result")
        .map(|block| block.tool_use_id.clone())
        .collect();

    EntryKind::User {
        text: (!texts.is_empty()).then(|| texts.concat()),
        answered,
    }
}

fn assistant_entry(message: Message) -> EntryKind {
    let blocks = message.body.blocks();

    let text = blocks
        .iter()
        .filter(|block| block.kind == "text")
        .map(|block| block.text.as_str())
        .collect();

    let tool_uses = blocks
        .iter()
        .filter(|block| block.kind == "tool_use")
        .map(|block| block.id.clone())
        .collect();

    EntryKind::Assistant {
        text,
        tool_uses,
        stop_reason: message.stop_reason,
    }
}
