use serde::{Deserialize, Serialize};

use crate::ids::EnvironmentId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileSource {
    Git,
    Walk,
}

/* null: chat folder; else reference folder id */
pub type RootId = Option<String>;

/* paths relative to root, sorted */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderFiles {
    pub environment_id: EnvironmentId,
    pub root: String,
    pub root_id: RootId,
    pub source: FileSource,
    pub files: Vec<String>,
    /* files that are symlinks; absent: none */
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<String>,
    /* reference roots only: files with uncommitted changes */
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changed: Vec<String>,
    pub truncated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineEnding {
    Lf,
    Crlf,
    Mixed,
    /* no line break at all */
    None,
}

/* a save sends this hash back */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileExact {
    /* SHA-256 of the raw bytes, lowercase hex */
    pub hash: String,
    pub line_ending: LineEnding,
    pub bom: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReadOnlyReason {
    /* the Allow file edits switch is off */
    EditsDisabled,
    MixedLineEndings,
    InvalidUtf8,
    Binary,
    TooLarge,
    Symlink,
    HardLink,
    ReferenceRoot,
    GitFolder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FileEdit {
    Editable,
    ReadOnly { reason: ReadOnlyReason },
}

/* absent: nobody saved from here */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FileWriter {
    Device { name: String },
    /* changed outside a save here */
    Other,
}

/* null exact: bytes not vouched for */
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_writer: Option<FileWriter>,
}
