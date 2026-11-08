use std::path::PathBuf;
use std::sync::Mutex;

use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_import::SessionRow;
use markhor_contract::session_scan::{FolderScan, fold_sessions};
use markhor_contract::session_store::{
    SessionCursor, SessionError, SessionPage, SessionQuery, SessionStore, SessionTail,
};

use crate::fake_lock::lock;

#[derive(Debug, Clone)]
pub struct FakeSession {
    pub row: SessionRow,
    pub folder: PathBuf,
    pub tail: Result<SessionTail, SessionError>,
}

/* scripted agent sessions; counts reads */
#[derive(Default)]
pub struct FakeSessions {
    sessions: Mutex<Vec<FakeSession>>,
    reads: Mutex<usize>,
}

impl FakeSessions {
    pub fn add(&self, session: FakeSession) {
        lock(&self.sessions).push(session);
    }

    pub fn reads(&self) -> usize {
        *lock(&self.reads)
    }
}

impl SessionStore for FakeSessions {
    fn list(&self, query: &SessionQuery) -> Result<SessionPage, SessionError> {
        let mut rows: Vec<SessionRow> = lock(&self.sessions)
            .iter()
            .filter(|session| query.folders.contains(&session.folder))
            .map(|session| session.row.clone())
            .filter(|row| {
                query
                    .after
                    .as_ref()
                    .is_none_or(|after| after.is_before(row.modified_ms, &row.native_session_id.0))
            })
            .collect();

        rows.sort_by(|a, b| {
            (b.modified_ms, &b.native_session_id.0).cmp(&(a.modified_ms, &a.native_session_id.0))
        });

        let more = rows.len() > query.limit;

        rows.truncate(query.limit);

        let next = rows.last().filter(|_| more).map(|row| SessionCursor {
            modified_ms: row.modified_ms,
            native_session_id: row.native_session_id.0.clone(),
        });

        Ok(SessionPage {
            sessions: rows,
            next,
            truncated: false,
        })
    }

    fn scan_folders(&self) -> Result<FolderScan, SessionError> {
        let seen = lock(&self.sessions)
            .iter()
            .map(|session| {
                (
                    session.folder.to_string_lossy().into_owned(),
                    session.row.modified_ms,
                )
            })
            .collect::<Vec<_>>();

        Ok(fold_sessions(seen, false))
    }

    fn read(&self, id: &NativeSessionId, folders: &[PathBuf]) -> Result<SessionTail, SessionError> {
        *lock(&self.reads) += 1;

        let sessions = lock(&self.sessions);
        let session = sessions
            .iter()
            .find(|session| session.row.native_session_id == *id)
            .ok_or(SessionError::NotFound)?;

        if !folders.contains(&session.folder) {
            return Err(SessionError::OtherFolder(
                session.folder.display().to_string(),
            ));
        }

        session.tail.clone()
    }
}
