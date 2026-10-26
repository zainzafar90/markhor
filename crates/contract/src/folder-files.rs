use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileSource {
    Git,
    Walk,
}

/* null is the chat folder; else an opaque id of one of its project's reference folders */
pub type RootId = Option<String>;

/* paths relative to root, sorted */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderFiles {
    pub environment_id: EnvironmentId,
    pub root: String,
    pub root_id: RootId,
    pub source: FileSource,
    pub files: Vec<String>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineEnding {
    Lf,
    Crlf,
    Mixed,
    /* the file has no line break */
    None,
}

/* facts about the exact bytes on disk; a save sends the hash back */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileExact {
    /* lowercase hex SHA-256 of every byte, never of the decoded text */
    pub hash: String,
    pub line_ending: LineEnding,
    pub bom: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadOnlyReason {
    /* the environment's Allow file edits switch is off */
    EditsDisabled,
    MixedLineEndings,
    InvalidUtf8,
    Binary,
    TooLarge,
    Symlink,
    HardLink,
    ReferenceRoot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FileEdit {
    Editable,
    ReadOnly { reason: ReadOnlyReason },
}

/* size is the whole file; text may be cut; exact is null until the read can vouch for the bytes */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileText {
    pub environment_id: EnvironmentId,
    pub root_id: RootId,
    pub path: String,
    pub size: u64,
    pub text: String,
    pub truncated: bool,
    pub exact: Option<FileExact>,
    pub edit: FileEdit,
}
