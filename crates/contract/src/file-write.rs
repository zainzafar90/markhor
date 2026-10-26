use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

fn is_false(value: &bool) -> bool {
    !*value
}

/* a hash that no longer matches is file_conflict, unless overwrite was confirmed */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileWriteRequest {
    pub path: String,
    pub text: String,
    pub expected_hash: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub overwrite_confirmed: bool,
}

/* hash and size are of the bytes now on disk */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileWriteReply {
    pub environment_id: EnvironmentId,
    pub path: String,
    pub hash: String,
    pub size: u64,
}

/* journaled so every device refreshes the viewer and the tree */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileSaved {
    pub path: String,
    pub hash: String,
    pub size: u64,
}
