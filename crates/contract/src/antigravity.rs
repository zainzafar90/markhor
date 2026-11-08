use serde::{Deserialize, Serialize};

/* the id Antigravity has as an ACP agent */
pub const ANTIGRAVITY_ID: &str = "antigravity";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AntigravityStatus {
    /* no pinned download for this machine */
    Unsupported,
    NotInstalled,
    Installing,
    SignedOut,
    SigningIn,
    Ready,
    /* installed, but the agent would not say */
    Unknown,
}

/* fixed classes: never raw agent or network text */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AntigravityProblem {
    DownloadFailed,
    ChecksumMismatch,
    ArchiveInvalid,
    DiskFailed,
    SignInFailed,
    SignInTimedOut,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AntigravityView {
    pub status: AntigravityStatus,
    pub version: Option<String>,
    /* false: a restart is due */
    pub loaded: bool,
    /* why the last install or sign-in ended badly */
    pub problem: Option<AntigravityProblem>,
    /* Google's page, while a sign-in waits for the person */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authorization_url: Option<String>,
}

/* the redirect URL the person copied from their browser */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AntigravityCallback {
    pub url: String,
}
