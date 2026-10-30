#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::context_window::{Compaction, ContextFill};
use rusqlite::params;

use super::{CONTEXT_READINGS_SQL, Reading, current_context};
use crate::store::open::open_writer;

fn fill(used: u64, window: Option<u64>) -> Reading {
    Reading::Fill(ContextFill {
        used_tokens: used,
        window_tokens: window,
    })
}

fn compacted(before: Option<u64>, after: Option<u64>) -> Reading {
    Reading::Compacted(Compaction {
        before_tokens: before,
        after_tokens: after,
    })
}

#[test]
fn no_readings_is_unknown_not_zero() {
    assert_eq!(current_context(&[]), None);
}

#[test]
fn the_newest_fill_wins() {
    let readings = [fill(124_000, Some(200_000)), fill(90_000, Some(200_000))];

    assert_eq!(
        current_context(&readings),
        Some(ContextFill {
            used_tokens: 124_000,
            window_tokens: Some(200_000),
        })
    );
}

#[test]
fn a_compaction_resets_the_fill_and_keeps_the_known_window() {
    let readings = [
        compacted(Some(182_000), Some(31_000)),
        fill(182_000, Some(200_000)),
    ];

    assert_eq!(
        current_context(&readings),
        Some(ContextFill {
            used_tokens: 31_000,
            window_tokens: Some(200_000),
        })
    );
}

#[test]
fn a_compaction_without_an_after_count_makes_the_fill_unknown() {
    let readings = [compacted(Some(182_000), None), fill(182_000, Some(200_000))];

    assert_eq!(current_context(&readings), None);
}

#[test]
fn a_fill_after_a_compaction_replaces_it() {
    let readings = [fill(40_000, None), compacted(None, Some(31_000))];

    assert_eq!(
        current_context(&readings),
        Some(ContextFill {
            used_tokens: 40_000,
            window_tokens: None,
        })
    );
}

#[test]
fn context_readings_use_indexes_and_never_scan_the_journal() {
    let dir = tempfile::tempdir().unwrap();
    let (conn, _) = open_writer(&dir.path().join("markhor.sqlite3")).unwrap();
    let mut statement = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {CONTEXT_READINGS_SQL}"))
        .unwrap();
    let plan = statement
        .query_map(params!["conversation"], |row| row.get::<_, String>(3))
        .unwrap()
        .map(|row| row.unwrap())
        .collect::<Vec<_>>()
        .join("\n");

    assert!(!plan.contains("SCAN j"), "{plan}");
    assert!(plan.contains("journal_by_type"), "{plan}");
}
