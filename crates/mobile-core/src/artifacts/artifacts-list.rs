use std::collections::HashSet;

use crate::ffi::ffi_records_chat::{ChatRow, RowBody};
use crate::ffi::ffi_records_show::FileCardKind;
use crate::pages::pages_rule::is_page;

const PROMPT_CHARS: usize = 60;

/* from: opening line of the turn's prompt */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ArtifactEntry {
    pub path: String,
    pub name: String,
    pub folder: String,
    pub kind: FileCardKind,
    pub size: u64,
    pub page: bool,
    /* the diff also lists this file */
    pub edited: bool,
    pub caption: Option<String>,
    pub from: Option<String>,
    pub row_key: String,
}

pub fn prompt_line(text: &str) -> Option<String> {
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;

    if line.chars().count() <= PROMPT_CHARS {
        return Some(line.to_owned());
    }

    let cut: String = line.chars().take(PROMPT_CHARS - 1).collect();

    Some(format!("{}…", cut.trim_end()))
}

pub fn folder_of(path: &str) -> String {
    path.rsplit_once('/')
        .map(|(folder, _)| folder.to_owned())
        .unwrap_or_default()
}

fn cards(rows: &[ChatRow]) -> Vec<(&ChatRow, Option<String>)> {
    let mut from = None;
    let mut found = Vec::new();

    for row in rows {
        match &row.body {
            RowBody::User { text, .. } => from = prompt_line(text),
            RowBody::FileCard { .. } => found.push((row, from.clone())),
            _ => {}
        }
    }

    found
}

/* pages first, then newest; latest card wins */
pub fn artifact_entries(rows: &[ChatRow]) -> Vec<ArtifactEntry> {
    let mut seen = HashSet::new();
    let mut entries = Vec::new();

    for (row, from) in cards(rows).into_iter().rev() {
        let RowBody::FileCard { files, caption } = &row.body else {
            continue;
        };

        for file in files.iter().filter(|file| seen.insert(file.path.clone())) {
            entries.push(ArtifactEntry {
                path: file.path.clone(),
                name: file.name.clone(),
                folder: folder_of(&file.path),
                kind: file.kind,
                size: file.size,
                page: is_page(&file.name, file.kind, file.size),
                edited: false,
                caption: caption.clone(),
                from: from.clone(),
                row_key: row.key.clone(),
            });
        }
    }

    entries.sort_by_key(|entry| !entry.page);

    entries
}
