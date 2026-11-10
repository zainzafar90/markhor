use std::collections::BTreeSet;

use markhor_contract::folder_files::{FileEdit, FileText, FolderFiles, ReadOnlyReason};

use crate::ffi::ffi_error::CoreError;
use crate::files::files_path::parent_of;

/* more lines than a phone scrolls comfortably */
pub const MAX_FILE_LINES: usize = 4_000;

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_folder: bool,
}

/* parent is None at the workspace root */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FolderView {
    pub folder: String,
    pub parent: Option<String>,
    pub entries: Vec<FileEntry>,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum FileBody {
    Text { lines: Vec<String>, cut: bool },
    Binary,
    TooLarge { bytes: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct FileView {
    pub path: String,
    pub size: u64,
    pub body: FileBody,
}

fn joined(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        return name.to_owned();
    }

    format!("{folder}/{name}")
}

pub fn folder_view(listing: FolderFiles, folder: &str) -> Result<FolderView, CoreError> {
    let prefix = if folder.is_empty() {
        String::new()
    } else {
        format!("{folder}/")
    };
    let mut folders = BTreeSet::new();
    let mut files = BTreeSet::new();

    for path in &listing.files {
        let Some(rest) = path.strip_prefix(&prefix) else {
            continue;
        };

        match rest.split_once('/') {
            Some((name, _)) => folders.insert(name.to_owned()),
            None => files.insert(rest.to_owned()),
        };
    }

    if !folder.is_empty() && folders.is_empty() && files.is_empty() {
        return Err(CoreError::Rejected {
            status: 404,
            code: "not_found".to_owned(),
            message: "That folder is not in the workspace.".to_owned(),
            retry_after_ms: None,
        });
    }

    let entry = |name: String, is_folder: bool| FileEntry {
        path: joined(folder, &name),
        name,
        is_folder,
    };
    let entries = folders
        .into_iter()
        .map(|name| entry(name, true))
        .chain(files.into_iter().map(|name| entry(name, false)))
        .collect();

    Ok(FolderView {
        folder: folder.to_owned(),
        parent: parent_of(folder),
        entries,
        truncated: listing.truncated,
    })
}

fn body_of(file: FileText) -> FileBody {
    match file.edit {
        FileEdit::ReadOnly {
            reason: ReadOnlyReason::Binary | ReadOnlyReason::InvalidUtf8,
        } => return FileBody::Binary,
        FileEdit::ReadOnly {
            reason: ReadOnlyReason::TooLarge,
        } => return FileBody::TooLarge { bytes: file.size },
        _ => {}
    }

    let mut lines: Vec<String> = file.text.lines().map(str::to_owned).collect();
    let cut = file.truncated || lines.len() > MAX_FILE_LINES;

    lines.truncate(MAX_FILE_LINES);
    FileBody::Text { lines, cut }
}

pub fn file_view(file: FileText) -> FileView {
    FileView {
        path: file.path.clone(),
        size: file.size,
        body: body_of(file),
    }
}
