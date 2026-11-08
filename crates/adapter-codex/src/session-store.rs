use std::ffi::OsString;
use std::path::{Path, PathBuf};

use markhor_contract::agent_home::resolve_home;
use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_scan::FolderScan;
use markhor_contract::session_store::{
    SessionError, SessionPage, SessionQuery, SessionStore, SessionTail, is_uuid,
};

use crate::session_list::list_page;
use crate::session_read::{find_rollout, read_tail};
use crate::session_scan::scan_folders;
use crate::session_title::read_thread_names;

pub const HOME_ENV: &str = "CODEX_HOME";

/* read-only view of $CODEX_HOME/sessions */
pub struct CodexSessions {
    pub root: Option<PathBuf>,
}

pub fn default_home(codex_home: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    match resolve_home(codex_home.as_deref(), home.as_deref()) {
        Some(dir) => Some(dir),
        None => home
            .filter(|home| !home.is_empty())
            .map(|home| PathBuf::from(home).join(".codex")),
    }
}

impl CodexSessions {
    pub fn from_env() -> Self {
        Self {
            root: default_home(std::env::var_os(HOME_ENV), std::env::var_os("HOME")),
        }
    }

    fn root(&self) -> Result<&Path, SessionError> {
        self.root.as_deref().ok_or(SessionError::NoHome)
    }
}

impl SessionStore for CodexSessions {
    fn list(&self, query: &SessionQuery) -> Result<SessionPage, SessionError> {
        list_page(self.root()?, query).map_err(|error| {
            tracing::warn!(%error, "could not list codex sessions");

            SessionError::Unreadable(error.kind().to_string())
        })
    }

    fn read(&self, id: &NativeSessionId, folders: &[PathBuf]) -> Result<SessionTail, SessionError> {
        if !is_uuid(&id.0) {
            return Err(SessionError::InvalidId);
        }

        let root = self.root()?;

        read_tail(
            &find_rollout(root, &id.0)?,
            folders,
            &read_thread_names(root),
        )
    }

    fn scan_folders(&self) -> Result<FolderScan, SessionError> {
        scan_folders(self.root()?).map_err(|error| {
            tracing::warn!(%error, "could not scan codex session folders");

            SessionError::Unreadable(error.kind().to_string())
        })
    }
}
