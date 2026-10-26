use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* the preview shows this many turns */
pub const PREVIEW_TURNS: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShareFormat {
    Markdown,
    Html,
}

/* tool steps are one line each; the rest is opt-in */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareInclude {
    pub tools: bool,
    pub tool_output: bool,
    pub thinking: bool,
    pub images: bool,
    pub bookmarks: bool,
}

/* turns are named by their user message's ordinal */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareRequest {
    pub format: ShareFormat,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_ordinal: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_ordinal: Option<u64>,
    pub include: ShareInclude,
    /* times are written in the reader's zone */
    pub utc_offset_minutes: i32,
    /* true: only the first turns come back */
    pub preview: bool,
}

/* already redacted; no ids, no paths outside the chat folder */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ShareItem {
    User {
        time: Option<String>,
        text: String,
        starred: bool,
        attachments: Vec<String>,
    },
    Agent {
        agent: String,
        model: String,
    },
    Reply {
        text: String,
    },
    Tool {
        line: String,
        output: Option<String>,
    },
    Thinking {
        text: String,
    },
    Notice {
        text: String,
    },
}

/* Markdown is built here; Html items are rendered by the page */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ShareBody {
    Markdown { text: String },
    Items { items: Vec<ShareItem> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareExport {
    pub environment_id: EnvironmentId,
    pub title: String,
    pub body: ShareBody,
    /* values replaced by [redacted] in the whole range */
    pub hidden: u32,
    /* turns in the range, and in the body */
    pub turns: u64,
    pub shown_turns: u64,
    /* Markdown size of the whole range */
    pub bytes: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_with_an_unknown_field_is_refused() {
        let body = r#"{"format":"markdown","include":{"tools":true,"tool_output":false,
            "thinking":false,"images":false,"bookmarks":false},
            "utc_offset_minutes":0,"preview":true,"redact":false}"#;

        assert!(serde_json::from_str::<ShareRequest>(body).is_err());
    }
}
