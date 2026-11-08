use std::collections::HashMap;
use std::path::{Path, PathBuf};

use markhor_contract::session_lines::{HEAD_BYTES, TailWindow, each_line, first_line, head_bytes};
use markhor_contract::session_store::{SessionError, SessionTail, same_folder};

use crate::session_list::{UNTITLED, read_meta};
use crate::session_rollout::{Said, parse_said};
use crate::session_title::without_preamble;
use crate::session_walk::{file_id, rollouts};

pub fn find_rollout(root: &Path, id: &str) -> Result<PathBuf, SessionError> {
    let (paths, truncated) = rollouts(root).map_err(unreadable)?;
    let found = paths
        .into_iter()
        .find(|path| file_id(path).as_deref() == Some(id));

    match found {
        Some(path) => Ok(path),
        None if truncated => Err(SessionError::Unreadable(
            "codex session search incomplete: walk limit reached".to_owned(),
        )),
        None => Err(SessionError::NotFound),
    }
}

fn unreadable(error: std::io::Error) -> SessionError {
    SessionError::Unreadable(error.kind().to_string())
}

/* streams the file once; memory stays bounded */
pub fn read_tail(
    path: &Path,
    folders: &[PathBuf],
    names: &HashMap<String, String>,
) -> Result<SessionTail, SessionError> {
    let (head, complete) = head_bytes(path, HEAD_BYTES).map_err(unreadable)?;
    let meta = read_meta(&head, complete)
        .ok_or_else(|| SessionError::Unreadable("unknown Codex format".to_owned()))?;
    let cwd = meta.cwd.clone().unwrap_or_default();

    if !same_folder(&cwd, folders) {
        return Err(SessionError::OtherFolder(cwd));
    }

    let mut events = TailWindow::default();
    let mut items = TailWindow::default();

    each_line(path, |line| match parse_said(line) {
        Some(Said::Event(role, text)) => events.push(role, &text),
        Some(Said::Item(role, text)) => items.push(role, &text),
        None => {}
    })
    .map_err(unreadable)?;

    /* old rollouts have no event messages */
    let window = if events.first_user().is_some() {
        events
    } else {
        items
    };
    let derived = window.first_user().map_or_else(
        || UNTITLED.to_owned(),
        |first| first_line(without_preamble(&first.text)),
    );
    let title = names.get(&meta.id).map_or(derived, |name| first_line(name));
    let (messages, total) = window.finish().ok_or(SessionError::Empty)?;

    Ok(SessionTail {
        title,
        messages,
        total,
        path: path.to_owned(),
    })
}
