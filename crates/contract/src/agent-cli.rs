use serde::{Deserialize, Serialize};

use crate::harness::Harness;
use crate::ids::EnvironmentId;

pub const MAX_UPDATE_OUTPUT_BYTES: usize = 32 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentCliStatus {
    Ready,
    NotInstalled,
    TooOld,
    SignedOut,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignInState {
    SignedIn,
    SignedOut,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderSignIn {
    pub provider: String,
    pub state: SignInState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateOutcome {
    Running,
    Updated,
    AlreadyLatest,
    Failed,
    /* timed out: it may have finished */
    Unknown,
}

/* output is a redacted tail of at most MAX_UPDATE_OUTPUT_BYTES */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentUpdateView {
    pub outcome: UpdateOutcome,
    pub from_version: Option<String>,
    pub to_version: Option<String>,
    pub exit_code: Option<i32>,
    pub last_line: Option<String>,
    pub output: String,
    pub started_at: String,
    pub ended_at: Option<String>,
}

/* only state, versions and fixed command lines; never CLI output */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentCliView {
    pub harness: Harness,
    pub status: AgentCliStatus,
    /* this server runs the agent */
    pub enabled: bool,
    pub binary_path: Option<String>,
    /* found in a usual folder that is not on the server's PATH */
    pub off_path_at: Option<String>,
    pub version: Option<String>,
    pub minimum_version: String,
    pub sign_in: SignInState,
    /* the label the CLI shows, such as an email */
    pub account: Option<String>,
    pub providers: Vec<ProviderSignIn>,
    /* one line: why this status and what to do */
    pub fix: Option<String>,
    pub update_command: String,
    pub login_command: String,
    pub install_command: Option<String>,
    pub checked_at: String,
    pub update: Option<AgentUpdateView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentCliList {
    pub environment_id: EnvironmentId,
    pub agents: Vec<AgentCliView>,
}

/* replayed: an update of this agent was already running */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentUpdateReply {
    pub environment_id: EnvironmentId,
    pub replayed: bool,
    pub update: AgentUpdateView,
}
