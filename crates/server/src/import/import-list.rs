use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, ProjectId};
use markhor_contract::session_import::SessionList;
use markhor_contract::session_store::{SessionCursor, SessionQuery};
use rusqlite::{Connection, OptionalExtension, params, params_from_iter};

use crate::command::receipt::parse_uuid;
use crate::import::accounts::{account_folders, account_stores, list_all};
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

    let folders = account_folders(app, request.harness).await?;
    let harness = request.harness;
    let mut page = with_sessions(adapter, move |store| {
        list_all(store, &account_stores(harness, &folders), &query)
    })
    .await?;

    let ids: Vec<String> = page
        .sessions
        .iter()
        .map(|row| row.native_session_id.0.clone())
        .collect();

    let chats = app
        .store
        .read(move |conn| chats_for(conn, harness, &ids))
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

/* one pass per page, in the order asked */
pub fn chats_for(
    conn: &Connection,
    harness: Harness,
    ids: &[String],
) -> Result<Vec<Option<ConversationId>>, OpError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let marks = (2..ids.len() + 2)
        .map(|at| format!("?{at}"))
        .collect::<Vec<_>>()
        .join(", ");

    let mut statement = conn.prepare(&format!(
        "SELECT conversation_id, resume_session_id, native_session_id FROM conversations
         WHERE harness = ?1 AND (resume_session_id IN ({marks}) OR native_session_id IN ({marks}))"
    ))?;

    let args = std::iter::once(harness.as_str()).chain(ids.iter().map(String::as_str));

    let rows = statement.query_map(params_from_iter(args), |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, Option<String>>(1)?,
            row.get::<_, String>(2)?,
        ))
    })?;

    let mut owners: HashMap<String, String> = HashMap::new();

    for row in rows {
        let (chat, resume, native) = row?;

        for id in resume.into_iter().chain([native]) {
            owners.entry(id).or_insert_with(|| chat.clone());
        }
    }

    ids.iter()
        .map(|id| {
            owners
                .get(id)
                .map(|chat| parse_uuid(chat).map(ConversationId))
                .transpose()
        })
        .collect()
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

#[cfg(test)]
#[path = "import-list-tests.rs"]
mod tests;
