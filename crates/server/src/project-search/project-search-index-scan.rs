use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use regex_automata::meta::Cache;

use crate::git::capped::Flow;
use crate::project_search::index_entry::{Entry, Index};
use crate::project_search::index_load::{Safe, read_rel, unchanged};
use crate::project_search::index_match::Matcher;
use crate::project_search::parse::{MAX_COUNT, Record};

/* clock and cancel flag are read once per this many files */
const CHECK_EVERY: usize = 256;

pub struct Scan<'a> {
    pub root: &'a Path,
    pub matcher: &'a Matcher,
    pub within: Option<&'a str>,
    pub cancel: &'a AtomicBool,
    pub deadline: Instant,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Done {
    Finished,
    Stopped,
    TimedOut,
    Cancelled,
}

/* files in index order; a matching file is re-checked against the disk first */
pub fn scan(
    index: &Index,
    ctx: &Scan,
    safe: &mut Safe,
    sink: &mut impl FnMut(Record) -> Flow,
) -> Done {
    let mut cache = ctx.matcher.cache();

    for (at, entry) in index.entries.iter().enumerate() {
        if at % CHECK_EVERY == 0 {
            if ctx.cancel.load(Ordering::Relaxed) {
                return Done::Cancelled;
            }

            if Instant::now() >= ctx.deadline {
                return Done::TimedOut;
            }
        }

        if !in_scope(&entry.path, ctx.within) {
            continue;
        }

        for record in file_records(entry, ctx, safe, &mut cache) {
            if sink(record) == Flow::Stop {
                return Done::Stopped;
            }
        }
    }

    Done::Finished
}

/* the folder filter names a folder or one file, never a name prefix */
pub fn in_scope(path: &str, within: Option<&str>) -> bool {
    let Some(within) = within else {
        return true;
    };

    path == within
        || path
            .strip_prefix(within)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn file_records(entry: &Entry, ctx: &Scan, safe: &mut Safe, cache: &mut Cache) -> Vec<Record> {
    let disk;
    let text: &[u8] = match &entry.text {
        Some(text) if !ctx.matcher.is_match(cache, text) => return Vec::new(),
        Some(text) if unchanged(ctx.root, entry) => text,
        _ => {
            let Some(bytes) = read_rel(ctx.root, safe, &entry.path) else {
                return Vec::new();
            };

            disk = bytes;

            &disk
        }
    };
    let mut records = Vec::new();

    ctx.matcher
        .lines(cache, text, MAX_COUNT, &mut |line, column, bytes| {
            records.push(Record {
                path: entry.path.to_string(),
                line,
                column,
                text: bytes.to_vec(),
            });
        });

    records
}

#[cfg(test)]
#[path = "project-search-index-scan-tests.rs"]
mod tests;
