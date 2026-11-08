use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

fn is_false(value: &bool) -> bool {
    !*value
}

/* stale hash is file_conflict unless confirmed */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileWriteRequest {
    pub path: String,
    pub text: String,
    pub expected_hash: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub overwrite_confirmed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileWriteReply {
    pub environment_id: EnvironmentId,
    pub path: String,
    pub hash: String,
    pub size: u64,
}

/* an empty file; the reply is a FileWriteReply */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileCreateRequest {
    pub path: String,
}

/* one file; never replaces the target */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileRenameRequest {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileRenameReply {
    pub environment_id: EnvironmentId,
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileSaved {
    pub path: String,
    pub hash: String,
    pub size: u64,
}

/* the per-environment Allow file edits switch */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileEditsSettings {
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEditsReply {
    pub environment_id: EnvironmentId,
    pub enabled: bool,
}
