use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

/* unknown: a state we have no word for */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum McpConnection {
    Connected,
    Pending,
    Failed,
    NeedsAuth,
    Disabled,
    Unknown,
    /* left out of a later full snapshot */
    Removed,
}

/* as the agent reported it */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpServerState {
    pub name: String,
    pub state: McpConnection,
}

/* the agent's sign-in page for one server */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpLoginReply {
    pub environment_id: EnvironmentId,
    pub authorization_url: String,
}

impl McpConnection {
    /* Claude init statuses; Codex startup statuses */
    pub fn from_agent_text(text: &str) -> Self {
        match text {
            "connected" | "ready" => Self::Connected,
            "pending" | "starting" => Self::Pending,
            "failed" | "cancelled" => Self::Failed,
            "needs-auth" | "needs_auth" => Self::NeedsAuth,
            "disabled" => Self::Disabled,
            _ => Self::Unknown,
        }
    }
}

/* called once, only after a successful sign-in */
pub type LoginDone = Box<dyn FnOnce(Vec<McpServerState>) + Send>;

/* the chat's own folder, account and thread */
pub struct McpLoginAsk<'a> {
    pub cwd: &'a Path,
    pub config_dir: Option<&'a Path>,
    pub thread: Option<&'a str>,
    pub server: &'a str,
    pub done: LoginDone,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agent_words_map_and_unknown_stays_unknown() {
        assert_eq!(
            McpConnection::from_agent_text("connected"),
            McpConnection::Connected
        );
        assert_eq!(
            McpConnection::from_agent_text("needs-auth"),
            McpConnection::NeedsAuth
        );
        assert_eq!(
            McpConnection::from_agent_text("starting"),
            McpConnection::Pending
        );
        assert_eq!(
            McpConnection::from_agent_text("failed"),
            McpConnection::Failed
        );
        assert_eq!(
            McpConnection::from_agent_text("weird"),
            McpConnection::Unknown
        );
    }

    #[test]
    fn states_serialize_in_snake_case() {
        let value = serde_json::to_value(McpServerState {
            name: "linear".into(),
            state: McpConnection::NeedsAuth,
        })
        .unwrap();

        assert_eq!(value["state"], "needs_auth");
    }
}
