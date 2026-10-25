use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::harness::Harness;
use zenro_contract::ids::{ConversationId, ProjectId};
use zenro_contract::session_import::SessionList;
use zenro_contract::session_store::{SessionCursor, SessionQuery};

use crate::command::receipt::parse_uuid;
use crate::import::source::{host_name, project_folders, session_adapter, with_sessions};
use crate::op_error::OpError;
use crate::project::row::live_project;
use crate::server_app::App;

pub const PAGE_LIMIT: usize = 50;

#[derive(Debug, Clone)]
pub struct ListRequest {
    pub project_id: ProjectId,
    pub harness: Harness,
    pub cursor: Option<String>,
    pub limit: usize,
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

pub async fn list_sessions(app: &App, request: ListRequest) -> Result<SessionList, OpError> {
    let project_id = request.project_id;
    let project = app
        .store
        .read(move |conn| live_project(conn, project_id))
        .await?;
    let adapter = session_adapter(&app.submit.adapters, request.harness)?;
    let after = request
        .cursor
        .as_deref()
        .map(|cursor| SessionCursor::decode(cursor).ok_or_else(|| OpError::invalid("bad cursor")))
        .transpose()?;
    let query = SessionQuery {
        folders: project_folders(&project.path),
        limit: request.limit.clamp(1, PAGE_LIMIT),
        after,
        now_ms: now_ms(),
    };
    let mut page = with_sessions(adapter, move |store| store.list(&query)).await?;
    let ids: Vec<String> = page
        .sessions
        .iter()
        .map(|row| row.native_session_id.0.clone())
        .collect();
    let harness = request.harness;
    let chats = app
        .store
        .read(move |conn| {
            ids.iter()
                .map(|id| chat_for(conn, harness, id))
                .collect::<Result<Vec<_>, OpError>>()
        })
        .await?;

    for (row, chat) in page.sessions.iter_mut().zip(chats) {
        row.conversation_id = chat;
    }

    Ok(SessionList {
        environment_id: app.environment_id(),
        host: host_name(),
        harness,
        sessions: page.sessions,
        next_cursor: page.next.map(|next| next.encode()),
        truncated: page.truncated,
    })
}

/* imported, or born here with that native id */
pub fn chat_for(
    conn: &Connection,
    harness: Harness,
    native_session_id: &str,
) -> Result<Option<ConversationId>, OpError> {
    let found: Option<String> = conn
        .prepare_cached(
            "SELECT conversation_id FROM conversations WHERE harness = ?1
             AND (resume_session_id = ?2 OR native_session_id = ?2) LIMIT 1",
        )?
        .query_row(params![harness.as_str(), native_session_id], |row| {
            row.get(0)
        })
        .optional()?;

    found
        .map(|id| parse_uuid(&id).map(ConversationId))
        .transpose()
}
