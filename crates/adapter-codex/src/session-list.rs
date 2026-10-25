use std::io;
use std::path::Path;

use zenro_contract::ids::NativeSessionId;
use zenro_contract::session_import::{ImportedRole, SessionReadiness, SessionRow};
use zenro_contract::session_lines::{HEAD_BYTES, first_line, head_bytes};
use zenro_contract::session_store::{
    OPEN_WINDOW_MS, SessionCursor, SessionPage, SessionQuery, same_folder,
};

use crate::session_rollout::{Meta, Said, parse_meta, parse_said, string_field};
use crate::session_walk::{Rollout, rollouts, stat_all};

pub const UNTITLED: &str = "Imported session";

/* reads first lines until the page is full */
pub fn list_page(root: &Path, query: &SessionQuery) -> io::Result<SessionPage> {
    let (paths, truncated) = rollouts(root)?;
    let mut rows = Vec::new();
    let mut remaining = stat_all(paths)
        .into_iter()
        .filter(|rollout| {
            query
                .after
                .as_ref()
                .is_none_or(|after| after.is_before(rollout.modified_ms, &rollout.id))
        })
        .peekable();

    while rows.len() < query.limit {
        let Some(rollout) = remaining.next() else {
            break;
        };

        if let Some(row) = session_row(&rollout, query) {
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

/* the first line, even when it outgrows the head */
pub fn read_meta(bytes: &[u8], complete: bool) -> Option<Meta> {
    let first = bytes.split(|byte| *byte == b'\n').next()?;
    let whole_line = complete || bytes.contains(&b'\n');

    if whole_line {
        return parse_meta(std::str::from_utf8(first).ok()?);
    }

    let subagent = std::str::from_utf8(first).is_ok_and(|text| text.contains("\"subagent"));

    Some(Meta {
        id: string_field(first, "id")?,
        cwd: string_field(first, "cwd"),
        subagent,
    })
}

fn session_row(rollout: &Rollout, query: &SessionQuery) -> Option<SessionRow> {
    let (bytes, complete) = head_bytes(&rollout.path, HEAD_BYTES)
        .inspect_err(|error| tracing::debug!(%error, "skipped an unreadable rollout"))
        .ok()?;
    let ours = |cwd: Option<&str>| cwd.is_some_and(|cwd| same_folder(cwd, &query.folders));
    let Some(meta) = read_meta(&bytes, complete) else {
        let first = bytes
            .split(|byte| *byte == b'\n')
            .next()
            .unwrap_or_default();
        let unknown = SessionReadiness::Unreadable {
            reason: "unknown Codex format".to_owned(),
        };

        return ours(string_field(first, "cwd").as_deref()).then(|| SessionRow {
            readiness: unknown,
            ..base_row(rollout, query)
        });
    };

    if meta.subagent || !ours(meta.cwd.as_deref()) {
        return None;
    }

    let prompt = first_prompt(&bytes);

    if prompt.is_none() && complete {
        return None;
    }

    let preview = prompt.as_deref().map(first_line);

    Some(SessionRow {
        title: preview.clone().unwrap_or_else(|| UNTITLED.to_owned()),
        preview,
        ..base_row(rollout, query)
    })
}

fn first_prompt(bytes: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(bytes);
    let mut item = None;

    for line in text.lines() {
        match parse_said(line) {
            Some(Said::Event(ImportedRole::User, text)) if !text.is_empty() => {
                return Some(text);
            }
            Some(Said::Item(ImportedRole::User, text)) if item.is_none() => item = Some(text),
            _ => {}
        }
    }

    item
}

fn base_row(rollout: &Rollout, query: &SessionQuery) -> SessionRow {
    SessionRow {
        native_session_id: NativeSessionId(rollout.id.clone()),
        title: UNTITLED.to_owned(),
        preview: None,
        modified_ms: rollout.modified_ms,
        size_bytes: rollout.size_bytes,
        maybe_open: query.now_ms.saturating_sub(rollout.modified_ms) < OPEN_WINDOW_MS,
        readiness: SessionReadiness::Ready,
        conversation_id: None,
    }
}
