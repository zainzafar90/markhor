use markhor_contract::git::DiffFileStatus;
use markhor_contract::pull_request_detail::{PrFile, PrFiles};
use markhor_contract::pull_request_facts::{PrCut, PrFailure};
use serde::Deserialize;

use crate::git::pr_read::valid_oid;
use crate::pull_request::json::unreadable;
use crate::pull_request::text::clean;

#[derive(Deserialize)]
pub struct Change {
    old_path: String,
    new_path: String,
    #[serde(default)]
    new_file: bool,
    #[serde(default)]
    renamed_file: bool,
    #[serde(default)]
    deleted_file: bool,
    #[serde(default)]
    pub diff: String,
    #[serde(default)]
    pub too_large: bool,
    #[serde(default)]
    pub collapsed: bool,
}

fn status_of(change: &Change) -> DiffFileStatus {
    if change.renamed_file {
        DiffFileStatus::Renamed
    } else if change.new_file {
        DiffFileStatus::Added
    } else if change.deleted_file {
        DiffFileStatus::Deleted
    } else {
        DiffFileStatus::Modified
    }
}

fn count(diff: &str, mark: char) -> u32 {
    let lines = diff.lines().filter(|line| line.starts_with(mark)).count();

    u32::try_from(lines).unwrap_or(u32::MAX)
}

pub fn path_of(change: &Change) -> String {
    let path = if change.deleted_file {
        &change.old_path
    } else {
        &change.new_path
    };

    clean(path, 4096).0
}

pub fn changes_of(text: &str) -> Result<Vec<Change>, PrFailure> {
    serde_json::from_str(text).map_err(|error| unreadable("mr diffs", error))
}

/* withheld diff is not zero lines */
fn file_of(change: Change) -> PrFile {
    let withheld = change.too_large || change.collapsed || change.diff.is_empty();

    PrFile {
        path: path_of(&change),
        old_path: change.renamed_file.then(|| clean(&change.old_path, 4096).0),
        status: status_of(&change),
        additions: (!withheld).then(|| count(&change.diff, '+')),
        deletions: (!withheld).then(|| count(&change.diff, '-')),
        binary: false,
        too_large: change.too_large || change.collapsed,
    }
}

pub fn files_of(text: &str, head: &str, changed: Option<u32>) -> Result<PrFiles, PrFailure> {
    if !valid_oid(head) {
        return Err(unreadable("mr files", "head is not a full commit id"));
    }

    let files: Vec<PrFile> = changes_of(text)?.into_iter().map(file_of).collect();
    let shown = u32::try_from(files.len()).unwrap_or(u32::MAX);

    Ok(PrFiles {
        head_sha: head.to_owned(),
        files,
        cut: PrCut {
            shown,
            total: shown.max(changed.unwrap_or(0)),
        },
    })
}
