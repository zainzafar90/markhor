//! T28: stale/incompatible queue projection rebuilds on restart from the
//! untouched journal and never exceeds the committed watermark.

mod support;

use support::*;
use zenro_intake::Store;
use zenro_intake::store::CatchUp;

fn seed(store: &Store, n: usize) {
    for i in 0..n {
        let conv = if i % 3 == 2 { OTHER_CONV } else { CONV };
        store
            .accept(
                conv,
                "mac",
                &zenro_intake::Submission::queue_next(&format!("cmd-{i}"), "seed"),
            )
            .unwrap();
    }
}

fn reopen(dir: &tempfile::TempDir) -> Store {
    Store::open(&dir.path().join("intake.sqlite3"), ENV).unwrap()
}

fn head(store: &Store) -> i64 {
    journal(store).last().map_or(0, |e| e.0)
}

fn assert_matches_fold(store: &Store) {
    for conv in [CONV, OTHER_CONV] {
        let view = store.queue_view(conv).unwrap();
        assert_eq!(
            view.entries,
            store.fold_queue_from_journal(conv).unwrap(),
            "{conv}"
        );
        assert_eq!(view.watermark, head(store));
        assert!(view.entries.iter().all(|e| e.event_seq <= view.watermark));
    }
}

#[test]
fn stale_watermark_replays_only_the_tail_on_restart() {
    let (dir, store) = temp_store();
    seed(&store, 6);
    let events = journal(&store);
    let cut = events[1].0;
    {
        let conn = raw(&store);
        conn.execute("DELETE FROM queue_view WHERE event_seq > ?1", [cut])
            .unwrap();
        conn.execute("UPDATE projection_meta SET watermark = ?1", [cut])
            .unwrap();
    }
    drop(store);

    let store = reopen(&dir);
    assert_eq!(
        store.opened_with,
        CatchUp::Tail {
            applied: events.len() - 2
        }
    );
    assert_eq!(journal(&store), events, "authoritative events untouched");
    assert_matches_fold(&store);
    assert_eq!(store.catch_up_projection().unwrap(), CatchUp::Current);
}

#[test]
fn incompatible_projection_version_forces_full_rebuild() {
    let (dir, store) = temp_store();
    seed(&store, 5);
    let events = journal(&store);
    {
        let conn = raw(&store);
        conn.execute("UPDATE projection_meta SET schema_version = 999", [])
            .unwrap();
        conn.execute(
            "INSERT INTO queue_view VALUES ('conv-1', 77, 'cmd-bogus', 'model-x', 3)",
            [],
        )
        .unwrap();
    }
    drop(store);

    let store = reopen(&dir);
    assert!(
        matches!(store.opened_with, CatchUp::Full { applied: 5, .. }),
        "{:?}",
        store.opened_with
    );
    assert_eq!(journal(&store), events);
    assert_matches_fold(&store);
}

#[test]
fn watermark_beyond_committed_journal_is_rebuilt_down() {
    let (dir, store) = temp_store();
    seed(&store, 3);
    raw(&store)
        .execute("UPDATE projection_meta SET watermark = 1000", [])
        .unwrap();
    drop(store);

    let store = reopen(&dir);
    assert!(matches!(store.opened_with, CatchUp::Full { .. }));
    assert_matches_fold(&store);
}

#[test]
fn reads_never_expose_projection_rows_beyond_watermark() {
    let (_dir, store) = temp_store();
    seed(&store, 2);
    raw(&store)
        .execute(
            "INSERT INTO queue_view VALUES ('conv-1', 99, 'cmd-phantom', 'model-x', 500)",
            [],
        )
        .unwrap();
    let view = store.queue_view(CONV).unwrap();
    assert!(view.entries.iter().all(|e| e.command_id != "cmd-phantom"));
}

#[test]
fn missing_projection_on_existing_journal_rebuilds_from_zero() {
    let (dir, store) = temp_store();
    seed(&store, 4);
    {
        let conn = raw(&store);
        conn.execute("DELETE FROM projection_meta", []).unwrap();
        conn.execute("DELETE FROM queue_view", []).unwrap();
    }
    drop(store);
    let store = reopen(&dir);
    assert!(matches!(
        store.opened_with,
        CatchUp::Full { applied: 4, .. }
    ));
    assert_matches_fold(&store);
}
