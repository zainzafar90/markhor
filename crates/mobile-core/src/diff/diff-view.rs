use markhor_contract::git::{DiffFile, DiffFileStatus, DiffPatch, DiffReply};

use crate::diff::diff_lines::{DiffLine, classify};

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum DiffFileState {
    Added,
    Modified,
    Deleted,
    Renamed,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum DiffPatchView {
    Text { lines: Vec<DiffLine> },
    Binary,
    TooLarge { bytes: u64 },
}

/* counts are None for binary files */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DiffFileView {
    pub path: String,
    pub old_path: Option<String>,
    pub state: DiffFileState,
    pub additions: Option<u32>,
    pub deletions: Option<u32>,
    pub patch: DiffPatchView,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DiffView {
    pub branch: Option<String>,
    pub base_branch: String,
    pub truncated: bool,
    pub files: Vec<DiffFileView>,
}

pub fn state_of(status: DiffFileStatus) -> DiffFileState {
    match status {
        DiffFileStatus::Added => DiffFileState::Added,
        DiffFileStatus::Modified => DiffFileState::Modified,
        DiffFileStatus::Deleted => DiffFileState::Deleted,
        DiffFileStatus::Renamed => DiffFileState::Renamed,
    }
}

fn patch_view(patch: DiffPatch) -> DiffPatchView {
    match patch {
        DiffPatch::Binary => DiffPatchView::Binary,
        DiffPatch::TooLarge { bytes } => DiffPatchView::TooLarge { bytes },
        DiffPatch::Text { text } => match classify(&text) {
            Some(lines) => DiffPatchView::Text { lines },
            None => DiffPatchView::TooLarge {
                bytes: text.len() as u64,
            },
        },
    }
}

fn file_view(file: DiffFile) -> DiffFileView {
    DiffFileView {
        path: file.path,
        old_path: file.old_path,
        state: state_of(file.status),
        additions: file.additions,
        deletions: file.deletions,
        patch: patch_view(file.patch),
    }
}

pub fn diff_view(reply: DiffReply) -> DiffView {
    DiffView {
        branch: reply.branch,
        base_branch: reply.base_branch,
        truncated: reply.truncated,
        files: reply.files.into_iter().map(file_view).collect(),
    }
}
