use std::path::{Path, PathBuf};

use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_scan::FolderScan;
use markhor_contract::session_store::{
    SessionError, SessionPage, SessionQuery, SessionStore, SessionTail, is_uuid,
};

use crate::session_list::list_page;
use crate::session_read::read_tail;
use crate::session_scan::scan_folders;
use crate::transcript::find_session_file;

/* read-only view of ~/.claude/projects */
pub struct ClaudeSessions {
    pub root: Option<PathBuf>,
}

impl ClaudeSessions {
    fn root(&self) -> Result<&Path, SessionError> {
        self.root.as_deref().ok_or(SessionError::NoHome)
    }
}

impl SessionStore for ClaudeSessions {
    fn list(&self, query: &SessionQuery) -> Result<SessionPage, SessionError> {
        list_page(self.root()?, query).map_err(|error| {
            tracing::warn!(%error, "could not list claude sessions");

            SessionError::Unreadable(error.kind().to_string())
        })
    }

    fn read(&self, id: &NativeSessionId, folders: &[PathBuf]) -> Result<SessionTail, SessionError> {
        if !is_uuid(&id.0) {
            return Err(SessionError::InvalidId);
        }

        let path = find_session_file(self.root()?, &id.0)
            .map_err(|error| SessionError::Unreadable(error.kind().to_string()))?
            .ok_or(SessionError::NotFound)?;

        read_tail(&path, folders)
    }

    fn scan_folders(&self) -> Result<FolderScan, SessionError> {
        scan_folders(self.root()?).map_err(|error| {
            tracing::warn!(%error, "could not scan claude session folders");

            SessionError::Unreadable(error.kind().to_string())
        })
    }
}
