use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use regex_automata::meta::Cache;

use crate::git::capped::Flow;
use crate::project_search::index_entry::{Entry, Index};
use crate::project_search::index_load::{read_rel, unchanged};
use crate::project_search::index_match::Matcher;
use crate::project_search::index_safe::Safe;
use crate::project_search::parse::{MAX_COUNT, Record};

/* clock and cancel flag checked per this many */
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

/* cached text trusted only while unchanged */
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

/* filter names folder or file, never a prefix */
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
        Some(text) if unchanged(ctx.root, entry) => {
            if !ctx.matcher.is_match(cache, text) {
                return Vec::new();
            }

            text
        }
        _ => {
            let Some(bytes) = read_rel(safe, &entry.path) else {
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
