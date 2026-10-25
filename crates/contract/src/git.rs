use serde::{Deserialize, Serialize};

use crate::ids::{ConversationId, EnvironmentId, WorktreeId};

/* past these, patches read too_large and files stop */
pub const DIFF_FILE_PATCH_CAP_BYTES: u64 = 256 * 1024;
pub const DIFF_TOTAL_PATCH_CAP_BYTES: u64 = 2 * 1024 * 1024;
pub const DIFF_FILE_CAP: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffFileStatus {
    Added,
    Modified,
    Deleted,
    Renamed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DiffPatch {
    Text { text: String },
    Binary,
    TooLarge { bytes: u64 },
}

/* counts are null for binary files */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffFile {
    pub path: String,
    pub old_path: Option<String>,
    pub status: DiffFileStatus,
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
    pub patch: DiffPatch,
}

/* computed on demand from git, never stored */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub branch: Option<String>,
    pub base_branch: String,
    pub base_commit: String,
    pub has_remote: bool,
    pub files: Vec<DiffFile>,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublishBody {
    #[serde(default)]
    pub message: Option<String>,
    /* answers a confirm_required */
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub confirmed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishReply {
    pub environment_id: EnvironmentId,
    pub conversation_id: ConversationId,
    pub worktree_id: WorktreeId,
    pub branch: String,
    pub commit: String,
    pub pr_url: Option<String>,
    pub pr_number: Option<u64>,
    pub published_repo_url: Option<String>,
}
