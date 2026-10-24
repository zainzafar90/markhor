use std::time::Duration;

use serde::Deserialize;
use ureq::Agent;

use crate::spike_config::Config;

pub const PAGE_LIMIT: u32 = 100;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Deserialize)]
pub struct BlockPage {
    pub journal_generation: u64,
    pub seq: u64,
    pub blocks: Vec<Block>,
    pub next_before: Option<u64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Block {
    pub block_id: String,
    pub ordinal: u64,
    #[serde(flatten)]
    pub kind: BlockKind,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BlockKind {
    UserText {
        text: String,
    },
    AssistantText {
        text: String,
    },
    Reasoning {
        text: String,
    },
    Tool {
        name: String,
        input_preview: String,
    },
    RunStatus {
        status: String,
    },
    Approval {
        tool_name: String,
        status: String,
    },
    #[serde(other)]
    Unknown,
}

#[derive(Debug)]
pub enum ApiError {
    Transport(String),
    Status(u16, String),
    Parse(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Transport(message) => write!(f, "transport: {message}"),
            Self::Status(code, body) => write!(f, "HTTP {code}: {body}"),
            Self::Parse(message) => write!(f, "parse: {message}"),
        }
    }
}

pub fn request_agent() -> Agent {
    Agent::config_builder()
        .timeout_global(Some(REQUEST_TIMEOUT))
        .http_status_as_error(false)
        .build()
        .new_agent()
}

pub fn parse_page(body: &str) -> Result<BlockPage, ApiError> {
    serde_json::from_str(body).map_err(|error| ApiError::Parse(error.to_string()))
}

pub fn page_url(config: &Config, chat: &str, before: Option<u64>) -> String {
    let base = format!(
        "{}/v1/conversations/{chat}/blocks?limit={PAGE_LIMIT}",
        config.base_url
    );

    match before {
        Some(before) => format!("{base}&before={before}"),
        None => base,
    }
}

pub fn fetch_page(
    agent: &Agent,
    config: &Config,
    chat: &str,
    before: Option<u64>,
) -> Result<BlockPage, ApiError> {
    let mut response = agent
        .get(&page_url(config, chat, before))
        .header("Authorization", &format!("Bearer {}", config.token))
        .call()
        .map_err(|error| ApiError::Transport(error.to_string()))?;
    let status = response.status().as_u16();
    let body = response
        .body_mut()
        .read_to_string()
        .map_err(|error| ApiError::Transport(error.to_string()))?;

    if status != 200 {
        return Err(ApiError::Status(status, body.chars().take(300).collect()));
    }

    parse_page(&body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_page_with_every_kind() {
        let body = r#"{
            "environment_id": "e", "journal_generation": 3, "seq": 42, "next_before": 7,
            "blocks": [
                {"block_id": "cmd:1", "ordinal": 1, "command_id": "c", "run_id": null,
                 "kind": "user_text", "text": "hi", "status": "succeeded", "recovery": null},
                {"block_id": "txt:r:0", "ordinal": 2, "command_id": null, "run_id": "r",
                 "kind": "assistant_text", "text": "**ok**"},
                {"block_id": "tool:r:t", "ordinal": 3, "command_id": null, "run_id": "r",
                 "kind": "tool", "tool_id": "t", "name": "Read", "input_preview": "a.rs",
                 "input_blob_id": null, "is_error": null, "output_preview": null, "blob_id": null},
                {"block_id": "x", "ordinal": 4, "command_id": null, "run_id": null,
                 "kind": "something_new"}
            ]
        }"#;
        let page = parse_page(body).unwrap();

        assert_eq!(
            (page.journal_generation, page.seq, page.next_before),
            (3, 42, Some(7))
        );
        assert!(matches!(&page.blocks[0].kind, BlockKind::UserText { text } if text == "hi"));
        assert!(
            matches!(&page.blocks[1].kind, BlockKind::AssistantText { text } if text == "**ok**")
        );
        assert!(matches!(&page.blocks[2].kind, BlockKind::Tool { name, .. } if name == "Read"));
        assert!(matches!(page.blocks[3].kind, BlockKind::Unknown));
        assert!(parse_page("{}").is_err());
    }
}
