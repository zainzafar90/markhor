use std::collections::HashSet;

use crate::artifacts::artifacts_list::{ArtifactEntry, artifact_entries, folder_of, prompt_line};
use crate::diff::diff_view::DiffFileState;
use crate::ffi::ffi_records_chat::{ChatRow, RowBody};

/* changed files past this are counted, not listed */
pub const CHANGED_CAP: usize = 200;

/* counts are None for binary or oversized files */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ChangedFile {
    pub path: String,
    pub state: DiffFileState,
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
}

/* None row_key: no edit step names it */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ChangedEntry {
    pub path: String,
    pub name: String,
    pub folder: String,
    pub created: bool,
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
    pub row_key: Option<String>,
    pub from: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ArtifactList {
    pub shown: Vec<ArtifactEntry>,
    pub changed: Vec<ChangedEntry>,
    /* distinct files listed */
    pub count: u32,
    /* changed files past the cap */
    pub more: u32,
}

struct Touch {
    path: String,
    row_key: String,
    from: Option<String>,
}

fn touches(rows: &[ChatRow]) -> Vec<Touch> {
    let mut from = None;
    let mut found = Vec::new();

    for row in rows {
        match &row.body {
            RowBody::User { text, .. } => from = prompt_line(text),
            RowBody::ToolGroup { tools, .. } => {
                for path in tools.iter().flat_map(|tool| &tool.edits) {
                    found.push(Touch {
                        path: path.clone(),
                        row_key: row.key.clone(),
                        from: from.clone(),
                    });
                }
            }
            _ => {}
        }
    }

    found
}

/* tool paths are absolute; diff paths are relative */
fn is_touch_of(touch: &Touch, file: &ChangedFile) -> bool {
    touch.path == file.path || touch.path.ends_with(&format!("/{}", file.path))
}

/* touched newest first, then diff order */
fn ordered(files: Vec<ChangedFile>, touches: &[Touch]) -> Vec<ChangedFile> {
    let mut rows: Vec<(Option<usize>, ChangedFile)> = files
        .into_iter()
        .map(|file| {
            let at = touches.iter().rposition(|touch| is_touch_of(touch, &file));

            (at, file)
        })
        .collect();

    rows.sort_by_key(|(at, _)| std::cmp::Reverse(*at));

    rows.into_iter().map(|(_, file)| file).collect()
}

fn entry_of(file: ChangedFile, touches: &[Touch]) -> ChangedEntry {
    let touch = touches.iter().rfind(|touch| is_touch_of(touch, &file));

    ChangedEntry {
        name: file
            .path
            .rsplit('/')
            .next()
            .unwrap_or(&file.path)
            .to_owned(),
        folder: folder_of(&file.path),
        created: file.state == DiffFileState::Added,
        additions: file.additions,
        deletions: file.deletions,
        row_key: touch.map(|found| found.row_key.clone()),
        from: touch.and_then(|found| found.from.clone()),
        path: file.path,
    }
}

/* a file in both stays shown, edited */
#[uniffi::export]
pub fn artifact_list(rows: Vec<ChatRow>, changes: Vec<ChangedFile>) -> ArtifactList {
    let live: Vec<ChangedFile> = changes
        .into_iter()
        .filter(|file| file.state != DiffFileState::Deleted)
        .collect();
    let live_paths: HashSet<&str> = live.iter().map(|file| file.path.as_str()).collect();
    let mut shown = artifact_entries(&rows);

    for entry in &mut shown {
        entry.edited = live_paths.contains(entry.path.as_str());
    }

    let shown_paths: HashSet<&str> = shown.iter().map(|entry| entry.path.as_str()).collect();
    let rest: Vec<ChangedFile> = live
        .iter()
        .filter(|file| !shown_paths.contains(file.path.as_str()))
        .cloned()
        .collect();
    let touches = touches(&rows);
    let mut rest = ordered(rest, &touches);
    let more = rest.len().saturating_sub(CHANGED_CAP);

    rest.truncate(CHANGED_CAP);

    let changed: Vec<ChangedEntry> = rest
        .into_iter()
        .map(|file| entry_of(file, &touches))
        .collect();

    ArtifactList {
        count: (shown.len() + changed.len()) as u32,
        more: more as u32,
        shown,
        changed,
    }
}
