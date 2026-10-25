use std::path::{Path, PathBuf};

use zenro_contract::session_lines::{
    HEAD_BYTES, TITLE_TAIL_BYTES, TailWindow, each_line, first_line, head_lines, tail_lines,
};
use zenro_contract::session_store::{SessionError, SessionTail, same_folder};

use crate::session_list::UNTITLED;
use crate::session_record::{Titles, parse_record};

/* streams the file once; memory stays bounded */
pub fn read_tail(path: &Path, folders: &[PathBuf]) -> Result<SessionTail, SessionError> {
    let unreadable = |error: std::io::Error| SessionError::Unreadable(error.kind().to_string());
    let head = head_lines(path, HEAD_BYTES).map_err(unreadable)?;
    let cwd = head
        .iter()
        .filter_map(|line| parse_record(line))
        .find_map(|record| record.cwd);

    if let Some(cwd) = cwd
        && !same_folder(&cwd, folders)
    {
        return Err(SessionError::OtherFolder(cwd));
    }

    let mut window = TailWindow::default();
    let mut titles = Titles::default();

    each_line(path, |line| {
        let Some(record) = parse_record(line) else {
            return;
        };

        titles.observe(&record);

        if let Some((role, text)) = record.message() {
            window.push(role, &text);
        }
    })
    .map_err(unreadable)?;

    for line in tail_lines(path, TITLE_TAIL_BYTES).unwrap_or_default() {
        if let Some(record) = parse_record(&line) {
            titles.observe(&record);
        }
    }

    let derived = window.first_user().map(|first| first_line(&first.text));
    let title = titles
        .own()
        .or(derived)
        .unwrap_or_else(|| UNTITLED.to_owned());
    let (messages, total) = window.finish().ok_or(SessionError::Empty)?;

    Ok(SessionTail {
        title,
        messages,
        total,
        path: path.to_owned(),
    })
}
