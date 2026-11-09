use std::path::{Path, PathBuf};

use markhor_adapter_claude::ClaudeSessions;
use markhor_adapter_codex::CodexSessions;
use markhor_contract::harness::Harness;
use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_import::SessionRow;
use markhor_contract::session_store::{
    SessionCursor, SessionError, SessionPage, SessionQuery, SessionStore, SessionTail,
};

use crate::account::store::list_active;
use crate::import::candidates::DEFAULT_ACCOUNT;
use crate::op_error::OpError;
use crate::server_app::App;

/* live accounts of one agent */
pub async fn account_rows(app: &App, harness: Harness) -> Result<Vec<(String, PathBuf)>, OpError> {
    let rows = app.store.read(|conn| list_active(conn)).await?;

    Ok(rows
        .into_iter()
        .filter(|row| row.harness == harness)
        .map(|row| (row.label, PathBuf::from(row.folder)))
        .collect())
}

/* every live account folder of one agent */
pub async fn account_folders(app: &App, harness: Harness) -> Result<Vec<PathBuf>, OpError> {
    let rows = account_rows(app, harness).await?;

    Ok(rows.into_iter().map(|(_, folder)| folder).collect())
}

/* only agents with readable session files have one */
pub fn labelled_stores(
    harness: Harness,
    rows: Vec<(String, PathBuf)>,
) -> Vec<(String, Box<dyn SessionStore>)> {
    rows.into_iter()
        .filter_map(|(label, folder)| Some((label, account_store(harness, &folder)?)))
        .collect()
}

/* only agents with readable session files have one */
pub fn account_stores(harness: Harness, folders: &[PathBuf]) -> Vec<Box<dyn SessionStore>> {
    folders
        .iter()
        .filter_map(|folder| account_store(harness, folder))
        .collect()
}

fn account_store(harness: Harness, folder: &Path) -> Option<Box<dyn SessionStore>> {
    let root = Some(folder.to_path_buf());

    match harness {
        Harness::Claude => Some(Box::new(ClaudeSessions { root })),
        Harness::Codex => Some(Box::new(CodexSessions { root })),
        Harness::Opencode | Harness::Cursor | Harness::Acp | Harness::Pi | Harness::Fake => None,
    }
}

/* a broken folder fails the list */
pub fn list_all(
    default: &dyn SessionStore,
    accounts: &[(String, Box<dyn SessionStore>)],
    query: &SessionQuery,
) -> Result<SessionPage, SessionError> {
    let mut merged = labelled_page(default, DEFAULT_ACCOUNT, query)?;
    let mut more = merged.next.is_some();

    for (label, store) in accounts {
        let page = labelled_page(store.as_ref(), label, query)?;

        more |= page.next.is_some();
        merged.truncated |= page.truncated;
        merged.sessions.extend(page.sessions);
    }

    merged.sessions.sort_by(|a, b| newest_first(b, a));
    more |= merged.sessions.len() > query.limit;
    merged.sessions.truncate(query.limit);
    merged.next = merged.sessions.last().filter(|_| more).map(cursor_of);

    Ok(merged)
}

fn labelled_page(
    store: &dyn SessionStore,
    label: &str,
    query: &SessionQuery,
) -> Result<SessionPage, SessionError> {
    let mut page = store.list(query)?;

    for row in &mut page.sessions {
        row.account = Some(label.to_owned());
    }

    Ok(page)
}

fn newest_first(a: &SessionRow, b: &SessionRow) -> std::cmp::Ordering {
    (a.modified_ms, &a.native_session_id.0).cmp(&(b.modified_ms, &b.native_session_id.0))
}

fn cursor_of(row: &SessionRow) -> SessionCursor {
    SessionCursor {
        modified_ms: row.modified_ms,
        native_session_id: row.native_session_id.0.clone(),
    }
}

/* the first folder that has the session */
pub fn read_any(
    default: &dyn SessionStore,
    accounts: &[Box<dyn SessionStore>],
    id: &NativeSessionId,
    folders: &[PathBuf],
) -> Result<SessionTail, SessionError> {
    let first = std::iter::once(default).chain(accounts.iter().map(|store| store.as_ref()));

    for store in first {
        match store.read(id, folders) {
            Err(SessionError::NotFound) => {}
            found => return found,
        }
    }

    Err(SessionError::NotFound)
}

#[cfg(test)]
#[path = "import-accounts-tests.rs"]
mod tests;
