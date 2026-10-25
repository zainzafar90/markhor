use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileSource {
    Git,
    Walk,
}

/* paths relative to root, sorted */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderFiles {
    pub environment_id: EnvironmentId,
    pub root: String,
    pub source: FileSource,
    pub files: Vec<String>,
    pub truncated: bool,
}

/* size is the whole file; text may be cut */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileText {
    pub environment_id: EnvironmentId,
    pub path: String,
    pub size: u64,
    pub text: String,
    pub truncated: bool,
}
