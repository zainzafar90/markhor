use std::path::{Path, PathBuf};

use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_import::{ImportedRole, SessionReadiness, SessionRow};
use markhor_contract::session_lines::{TailWindow, first_line};
use markhor_contract::session_scan::{FolderScan, fold_sessions};
use markhor_contract::session_store::{
    FolderMatch, OPEN_WINDOW_MS, SOURCE_FILE_CAP, SessionCursor, SessionError, SessionPage,
    SessionQuery, SessionStore, SessionTail, same_folder,
};
use rusqlite::Connection;

use crate::launch::is_native_id;
use crate::session_open::OpenedStore;
use crate::session_schema::{UNRECOGNISED, is_recognised};
use crate::session_sql::{
    OpenError, SessionHead, each_text, first_prompt, head, heads, open_read_only, size_bytes,
};

pub const UNTITLED: &str = "Imported session";
const ID_PREFIX: &str = "ses_";
/* OpenCode's placeholder titles */
const PLACEHOLDERS: [&str; 2] = ["New session - ", "Child session - "];

pub fn is_session_id(id: &str) -> bool {
    is_native_id(id, ID_PREFIX)
}

/* read-only view of OpenCode's local database */
pub struct OpenCodeSessions {
    pub db: Option<PathBuf>,
}

pub fn default_db(
    xdg_data: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> Option<PathBuf> {
    let base = match xdg_data.filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(home.filter(|home| !home.is_empty())?).join(".local/share"),
    };

    Some(base.join("opencode/opencode.db"))
}

impl OpenCodeSessions {
    pub fn from_env() -> Self {
        Self {
            db: default_db(std::env::var_os("XDG_DATA_HOME"), std::env::var_os("HOME")),
        }
    }

    fn path(&self) -> Result<&Path, SessionError> {
        self.db.as_deref().ok_or(SessionError::NoHome)
    }

    /* missing or unreadable store reads as no sessions */
    fn connect(&self) -> Result<Option<OpenedStore>, SessionError> {
        let path = self.path()?;

        match open_read_only(path).and_then(checked) {
            Ok(conn) => Ok(Some(conn)),
            Err(OpenError::Unrecognised) => Err(SessionError::Unreadable(UNRECOGNISED.to_owned())),
            Err(OpenError::TooLarge) => Err(SessionError::Unreadable(
                "OpenCode's store is too large to copy; start OpenCode, then retry".to_owned(),
            )),
            Err(OpenError::Changed) => Err(SessionError::Unreadable(
                "OpenCode's store changed while reading; try again".to_owned(),
            )),
            Err(error) => {
                tracing::warn!(%error, "opencode session store is not readable");

                Ok(None)
            }
        }
    }
}

/* not-a-database stays "no sessions"; other layouts are errors */
fn checked(conn: OpenedStore) -> Result<OpenedStore, OpenError> {
    match is_recognised(&conn) {
        Ok(true) => Ok(conn),
        Ok(false) => Err(OpenError::Unrecognised),
        Err(error) => Err(OpenError::Sqlite(error)),
    }
}

fn unreadable(error: rusqlite::Error) -> SessionError {
    tracing::warn!(%error, "could not read opencode sessions");

    SessionError::Unreadable("opencode store query failed".to_owned())
}

fn is_placeholder(title: &str) -> bool {
    title.trim().is_empty() || PLACEHOLDERS.iter().any(|mark| title.starts_with(mark))
}

fn title_of(head: &SessionHead, prompt: Option<&str>) -> String {
    if !is_placeholder(&head.title) {
        return first_line(&head.title);
    }

    prompt.map_or_else(|| UNTITLED.to_owned(), first_line)
}

fn row_of(conn: &Connection, head: &SessionHead, query: &SessionQuery) -> Option<SessionRow> {
    let prompt = first_prompt(conn, &head.id)
        .inspect_err(|error| tracing::warn!(%error, "skipped an unreadable opencode session"))
        .ok()?;
    let preview = prompt.as_deref().map(first_line);

    Some(SessionRow {
        native_session_id: NativeSessionId(head.id.clone()),
        title: title_of(head, prompt.as_deref()),
        preview,
        modified_ms: head.modified_ms,
        size_bytes: size_bytes(conn, &head.id).unwrap_or(0),
        maybe_open: query.now_ms.saturating_sub(head.modified_ms) < OPEN_WINDOW_MS,
        readiness: SessionReadiness::Ready,
        conversation_id: None,
        account: None,
    })
}

fn list_page(conn: &Connection, query: &SessionQuery) -> rusqlite::Result<SessionPage> {
    let mut all = heads(conn, SOURCE_FILE_CAP + 1)?;
    let truncated = all.len() > SOURCE_FILE_CAP;
    let mut matcher = FolderMatch::default();

    all.truncate(SOURCE_FILE_CAP);

    let mut remaining = all
        .into_iter()
        .filter(|head| {
            query
                .after
                .as_ref()
                .is_none_or(|after| after.is_before(head.modified_ms, &head.id))
        })
        .filter(|head| matcher.ours(&head.directory, &query.folders))
        .peekable();
    let mut rows = Vec::new();

    while rows.len() < query.limit {
        let Some(head) = remaining.next() else { break };

        rows.extend(row_of(conn, &head, query).filter(|row| row.preview.is_some()));
    }

    let next = remaining
        .peek()
        .and(rows.last())
        .map(|row: &SessionRow| SessionCursor {
            modified_ms: row.modified_ms,
            native_session_id: row.native_session_id.0.clone(),
        });

    Ok(SessionPage {
        sessions: rows,
        next,
        truncated,
    })
}

fn role_of(role: &str) -> Option<ImportedRole> {
    match role {
        "user" => Some(ImportedRole::User),
        "assistant" => Some(ImportedRole::Assistant),
        _ => None,
    }
}

impl SessionStore for OpenCodeSessions {
    fn list(&self, query: &SessionQuery) -> Result<SessionPage, SessionError> {
        let Some(conn) = self.connect()? else {
            return Ok(SessionPage::default());
        };

        match list_page(&conn, query) {
            Ok(page) => Ok(page),
            Err(error) => {
                tracing::warn!(%error, "could not list opencode sessions");

                Ok(SessionPage::default())
            }
        }
    }

    fn read(&self, id: &NativeSessionId, folders: &[PathBuf]) -> Result<SessionTail, SessionError> {
        if !is_session_id(&id.0) {
            return Err(SessionError::InvalidId);
        }

        let conn = self.connect()?.ok_or(SessionError::NotFound)?;
        let (found, child) = head(&conn, &id.0)
            .map_err(unreadable)?
            .ok_or(SessionError::NotFound)?;

        if child {
            return Err(SessionError::NotFound);
        }

        if !same_folder(&found.directory, folders) {
            return Err(SessionError::OtherFolder(found.directory));
        }

        let mut window = TailWindow::default();

        each_text(&conn, &id.0, |role, text| {
            if let Some(role) = role_of(role) {
                window.push(role, text);
            }
        })
        .map_err(unreadable)?;

        let derived = window.first_user().map(|first| first.text.clone());
        let title = title_of(&found, derived.as_deref());
        let (messages, total) = window.finish().ok_or(SessionError::Empty)?;

        Ok(SessionTail {
            title,
            messages,
            total,
            path: self.path()?.to_owned(),
        })
    }

    fn scan_folders(&self) -> Result<FolderScan, SessionError> {
        let Some(conn) = self.connect()? else {
            return Ok(FolderScan::default());
        };

        match heads(&conn, SOURCE_FILE_CAP + 1) {
            Ok(all) => {
                let truncated = all.len() > SOURCE_FILE_CAP;
                let seen = all
                    .into_iter()
                    .take(SOURCE_FILE_CAP)
                    .map(|head| (head.directory, head.modified_ms));

                Ok(fold_sessions(seen, truncated))
            }
            Err(error) => {
                tracing::warn!(%error, "could not scan opencode session folders");

                Ok(FolderScan::default())
            }
        }
    }
}
