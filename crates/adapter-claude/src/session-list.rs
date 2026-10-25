use std::io;
use std::path::Path;

use zenro_contract::ids::NativeSessionId;
use zenro_contract::session_import::{ImportedRole, SessionReadiness, SessionRow};
use zenro_contract::session_lines::{
    HEAD_BYTES, TITLE_TAIL_BYTES, first_line, head_lines, tail_lines,
};
use zenro_contract::session_store::{
    OPEN_WINDOW_MS, SessionCursor, SessionPage, SessionQuery, same_folder,
};

use crate::session_dirs::{Candidate, candidates};
use crate::session_record::{Titles, parse_record};

pub const UNTITLED: &str = "Imported session";

pub fn list_page(root: &Path, query: &SessionQuery) -> io::Result<SessionPage> {
    let (found, truncated) = candidates(root, &query.folders)?;
    let mut rows = Vec::new();
    let mut remaining = found
        .into_iter()
        .filter(|found| {
            query
                .after
                .as_ref()
                .is_none_or(|after| after.is_before(found.modified_ms, &found.id))
        })
        .peekable();

    while rows.len() < query.limit {
        let Some(candidate) = remaining.next() else {
            break;
        };

        if let Some(row) = session_row(&candidate, query) {
            rows.push(row);
        }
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

/* None: another folder, or nothing to import */
fn session_row(candidate: &Candidate, query: &SessionQuery) -> Option<SessionRow> {
    let row = |title: String, preview: Option<String>, readiness| SessionRow {
        native_session_id: NativeSessionId(candidate.id.clone()),
        title,
        preview,
        modified_ms: candidate.modified_ms,
        size_bytes: candidate.size_bytes,
        maybe_open: query.now_ms.saturating_sub(candidate.modified_ms) < OPEN_WINDOW_MS,
        readiness,
        conversation_id: None,
    };
    let unreadable = |reason: String| {
        let readiness = SessionReadiness::Unreadable { reason };

        Some(row(UNTITLED.to_owned(), None, readiness))
    };
    let head = match head_lines(&candidate.path, HEAD_BYTES) {
        Ok(head) => head,
        Err(error) => return unreadable(format!("cannot read: {}", error.kind())),
    };
    let records: Vec<_> = head.iter().filter_map(|line| parse_record(line)).collect();

    if records.is_empty() {
        return unreadable("unknown format".to_owned());
    }

    let cwd = records.iter().find_map(|record| record.cwd.as_deref());

    if cwd.is_some_and(|cwd| !same_folder(cwd, &query.folders)) {
        return None;
    }

    let mut titles = Titles::default();

    records.iter().for_each(|record| titles.observe(record));

    let prompt = records
        .iter()
        .filter_map(|record| record.message())
        .find(|(role, _)| *role == ImportedRole::User)
        .map(|(_, text)| text);
    let whole_file = candidate.size_bytes <= HEAD_BYTES;

    if prompt.is_none() && whole_file {
        return None;
    }

    for line in tail_lines(&candidate.path, TITLE_TAIL_BYTES).unwrap_or_default() {
        if let Some(record) = parse_record(&line) {
            titles.observe(&record);
        }
    }

    let preview = prompt.as_deref().map(first_line);
    let title = titles
        .own()
        .or_else(|| preview.clone())
        .unwrap_or_else(|| UNTITLED.to_owned());

    Some(row(title, preview, SessionReadiness::Ready))
}
