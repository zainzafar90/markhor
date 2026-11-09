use std::collections::{HashMap, HashSet};

use markhor_contract::checkpoint::{ChangeKind, FileChange};

use crate::checkpoint::git::{Deadline, GitEnv};
use crate::checkpoint::name_bytes::RawNames;
use crate::git::command::ToolError;

/* restore needs every path; past this, partial */
pub const MAX_SUMMARY_FILES: usize = 10_000;

/* name list over this is refused, never cut */
const MAX_METADATA_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub changes: Vec<FileChange>,
    /* every changed path, kept or not */
    pub total: u64,
    /* binary new paths; their counts stay 0/0 */
    pub binary: HashSet<String>,
}

/* renames detected; binaries count 0/0 */
pub async fn summarize(
    store: &GitEnv,
    from: &str,
    to: &str,
    deadline: Deadline,
) -> Result<Summary, ToolError> {
    let names = [
        "-c",
        "diff.relative=false",
        "diff-tree",
        "-r",
        "-M",
        "-z",
        "--name-status",
        from,
        to,
    ];
    let counts = ["diff-tree", "-r", "-M", "-z", "--numstat", from, to];
    let status = store.ok_capped(&names, MAX_METADATA_BYTES, deadline);
    let numstat = store.ok_capped(&counts, MAX_METADATA_BYTES, deadline);
    let (status, numstat) = tokio::try_join!(status, numstat)?;

    let mut names = RawNames::default();

    for name in status_names(&status) {
        names.note(name).map_err(ToolError::Failed)?;
    }

    let mut summary = join_counts(parse_status(&status), parse_numstat(&numstat));

    for change in &mut summary.changes {
        change.path_hex = names.hex_of(&change.path);
        change.from_hex = change.from.as_deref().and_then(|from| names.hex_of(from));
    }

    summary.binary = binary_paths(&numstat);

    Ok(summary)
}

/* the names of a -z name-status listing, as bytes */
fn status_names(out: &[u8]) -> Vec<&[u8]> {
    let mut parts = out.split(|byte| *byte == 0);
    let mut names = Vec::new();

    while let Some(code) = parts.next() {
        let Some(first) = parts.next() else {
            break;
        };

        names.push(first);

        if matches!(code.first(), Some(b'R' | b'C'))
            && let Some(second) = parts.next()
        {
            names.push(second);
        }
    }

    names
}

type Named = (ChangeKind, Option<String>, String);

pub fn parse_status(out: &[u8]) -> Vec<Named> {
    let mut parts = out.split(|byte| *byte == 0).map(text);
    let mut named = Vec::new();

    while let Some(code) = parts.next() {
        let Some(first) = parts.next() else {
            break;
        };

        match code.chars().next() {
            Some('R' | 'C') => {
                let Some(second) = parts.next() else {
                    break;
                };

                named.push((ChangeKind::Renamed, Some(first), second));
            }
            Some('A') => named.push((ChangeKind::Added, None, first)),
            Some('D') => named.push((ChangeKind::Deleted, None, first)),
            _ => named.push((ChangeKind::Modified, None, first)),
        }
    }

    named
}

/* by the new path; None counts mean binary */
fn numstat_records(out: &[u8]) -> Vec<(String, Option<(u64, u64)>)> {
    let mut parts = out.split(|byte| *byte == 0).map(text);
    let mut records = Vec::new();

    while let Some(head) = parts.next() {
        let mut fields = head.splitn(3, '\t');
        let (Some(added), Some(deleted), Some(path)) =
            (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let key = if path.is_empty() {
            parts.next();
            parts.next().unwrap_or_default()
        } else {
            path.to_owned()
        };

        records.push((key, added.parse().ok().zip(deleted.parse().ok())));
    }

    records
}

/* keyed by the new path */
pub fn parse_numstat(out: &[u8]) -> HashMap<String, (u64, u64)> {
    numstat_records(out)
        .into_iter()
        .map(|(path, counts)| (path, counts.unwrap_or((0, 0))))
        .collect()
}

fn binary_paths(out: &[u8]) -> HashSet<String> {
    numstat_records(out)
        .into_iter()
        .filter_map(|(path, counts)| counts.is_none().then_some(path))
        .collect()
}

fn join_counts(named: Vec<Named>, counts: HashMap<String, (u64, u64)>) -> Summary {
    let total = named.len() as u64;
    let changes = named
        .into_iter()
        .take(MAX_SUMMARY_FILES)
        .map(|(kind, from, path)| {
            let (added, deleted) = counts.get(&path).copied().unwrap_or((0, 0));

            FileChange {
                path,
                kind,
                from,
                path_hex: None,
                from_hex: None,
                added,
                deleted,
            }
        })
        .collect();

    Summary {
        changes,
        total,
        binary: HashSet::new(),
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[cfg(test)]
#[path = "checkpoint-summary-tests.rs"]
mod tests;
