use markhor_contract::ids::NativeSessionId;
use markhor_contract::session_import::{ImportedRole, SessionReadiness, SessionRow};
use markhor_contract::session_lines::first_line;
use markhor_contract::session_store::{
    FolderMatch, OPEN_WINDOW_MS, SOURCE_FILE_CAP, SessionCursor, SessionPage, SessionQuery,
};
use rusqlite::Connection;

use crate::session_sql::{SessionHead, first_prompt, heads, size_bytes};

pub const UNTITLED: &str = "Imported session";
/* OpenCode's placeholder titles */
const PLACEHOLDERS: [&str; 2] = ["New session - ", "Child session - "];

fn is_placeholder(title: &str) -> bool {
    title.trim().is_empty() || PLACEHOLDERS.iter().any(|mark| title.starts_with(mark))
}

pub fn title_of(head: &SessionHead, prompt: Option<&str>) -> String {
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

pub fn list_page(conn: &Connection, query: &SessionQuery) -> rusqlite::Result<SessionPage> {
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

pub fn role_of(role: &str) -> Option<ImportedRole> {
    match role {
        "user" => Some(ImportedRole::User),
        "assistant" => Some(ImportedRole::Assistant),
        _ => None,
    }
}
