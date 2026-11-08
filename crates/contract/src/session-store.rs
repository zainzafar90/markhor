use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::ids::NativeSessionId;
use crate::session_folder_key::folder_key;
use crate::session_import::{ImportedMessage, SessionRow};
use crate::session_scan::FolderScan;

/* maybe open when written this recently */
pub const OPEN_WINDOW_MS: u64 = 120_000;
/* files considered per source, newest first */
pub const SOURCE_FILE_CAP: usize = 5_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCursor {
    pub modified_ms: u64,
    pub native_session_id: String,
}

impl SessionCursor {
    pub fn encode(&self) -> String {
        format!("{}:{}", self.modified_ms, self.native_session_id)
    }

    pub fn decode(text: &str) -> Option<Self> {
        let (millis, id) = text.split_once(':')?;

        Some(Self {
            modified_ms: millis.parse().ok()?,
            native_session_id: id.to_owned(),
        })
    }

    /* newest first, then id descending */
    pub fn is_before(&self, modified_ms: u64, id: &str) -> bool {
        (modified_ms, id) < (self.modified_ms, self.native_session_id.as_str())
    }
}

#[derive(Debug, Clone)]
pub struct SessionQuery {
    /* the real path first, then the project's own */
    pub folders: Vec<PathBuf>,
    pub limit: usize,
    pub after: Option<SessionCursor>,
    pub now_ms: u64,
}

#[derive(Debug, Clone, Default)]
pub struct SessionPage {
    pub sessions: Vec<SessionRow>,
    pub next: Option<SessionCursor>,
    pub truncated: bool,
}

/* the last messages plus the first user message */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionTail {
    pub title: String,
    pub messages: Vec<ImportedMessage>,
    pub total: u64,
    pub path: PathBuf,
}

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
pub enum SessionError {
    #[error("this agent cannot list its sessions")]
    Unsupported,
    #[error("the agent's session folder is not known")]
    NoHome,
    #[error("no session with that id")]
    NotFound,
    #[error("session ids are UUIDs")]
    InvalidId,
    #[error("that session belongs to {0}, not this project")]
    OtherFolder(String),
    #[error("the session has no user message")]
    Empty,
    #[error("could not read the session: {0}")]
    Unreadable(String),
}

/* read-only: never writes, renames or deletes */
pub trait SessionStore: Send + Sync {
    fn list(&self, query: &SessionQuery) -> Result<SessionPage, SessionError>;

    fn read(&self, id: &NativeSessionId, folders: &[PathBuf]) -> Result<SessionTail, SessionError>;

    /* every recorded folder; stats and prefix reads only */
    fn scan_folders(&self) -> Result<FolderScan, SessionError> {
        Err(SessionError::Unsupported)
    }
}

pub fn is_uuid(text: &str) -> bool {
    uuid::Uuid::parse_str(text).is_ok_and(|id| id.hyphenated().to_string() == text.to_lowercase())
}

/* same folder, comparing real paths */
pub fn same_folder(recorded: &str, folders: &[PathBuf]) -> bool {
    let recorded = Path::new(recorded);

    if folders.iter().any(|folder| folder == recorded) {
        return true;
    }

    let recorded = folder_key(recorded);

    folders.iter().any(|folder| folder_key(folder) == recorded)
}

/* one real-path check per distinct recorded folder */
#[derive(Debug, Default)]
pub struct FolderMatch {
    seen: HashMap<String, bool>,
}

impl FolderMatch {
    pub fn ours(&mut self, recorded: &str, folders: &[PathBuf]) -> bool {
        if let Some(known) = self.seen.get(recorded) {
            return *known;
        }

        let verdict = same_folder(recorded, folders);

        self.seen.insert(recorded.to_owned(), verdict);
        verdict
    }
}
