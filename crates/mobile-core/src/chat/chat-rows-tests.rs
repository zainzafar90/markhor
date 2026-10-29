use super::*;

fn note(text: &str) -> RowBody {
    RowBody::Notice { text: text.into() }
}

fn filled(count: usize) -> RowStore {
    let mut store = RowStore::default();

    for n in 0..count {
        store.push(&format!("r{n}"), note("x"));
    }

    store
}

#[test]
fn a_tail_update_reports_only_that_key() {
    let mut store = filled(500);
    let seen = store.revision();

    store.update("r499", note("longer"));

    let delta = store.delta_since(seen);

    assert_eq!(delta.updated, vec!["r499".to_owned()]);
    assert!(delta.inserted.is_empty() && delta.removed.is_empty());
    assert_eq!(delta.total, 500);
}

#[test]
fn an_unchanged_body_does_not_bump_the_revision() {
    let mut store = filled(3);
    let seen = store.revision();

    store.update("r1", note("x"));

    assert_eq!(store.revision(), seen);
}

#[test]
fn an_appended_row_is_placed_at_the_end() {
    let mut store = filled(2);
    let seen = store.revision();

    store.push("tail", note("new"));

    let delta = store.delta_since(seen);

    assert_eq!(
        delta.inserted,
        vec![RowInsert {
            key: "tail".into(),
            index: 2
        }]
    );
}

#[test]
fn older_pages_land_in_front_with_final_indexes() {
    let mut store = filled(2);
    let seen = store.revision();

    store.prepend(vec![("a".into(), note("a")), ("b".into(), note("b"))]);

    let delta = store.delta_since(seen);
    let indexes: Vec<u32> = delta.inserted.iter().map(|insert| insert.index).collect();

    assert_eq!(indexes, vec![0, 1]);
    assert_eq!(store.keys(), ["a", "b", "r0", "r1"]);
}

#[test]
fn a_row_inserted_then_removed_leaves_no_trace() {
    let mut store = filled(1);
    let seen = store.revision();

    store.push("temp", note("t"));
    store.remove("temp");

    let delta = store.delta_since(seen);

    assert!(delta.inserted.is_empty() && delta.removed.is_empty());
}

#[test]
fn a_removed_row_is_reported_and_later_rows_shift() {
    let mut store = filled(3);
    let seen = store.revision();

    store.remove("r1");

    assert_eq!(store.delta_since(seen).removed, vec!["r1".to_owned()]);
    assert_eq!(store.get("r2").map(|row| row.key.as_str()), Some("r2"));
}

#[test]
fn a_revision_older_than_the_log_asks_for_a_reset() {
    let mut store = filled(2);

    for n in 0..LOG_CAP + 5 {
        store.update("r0", note(&n.to_string()));
    }

    assert!(store.delta_since(0).reset);
    assert!(!store.delta_since(store.revision()).reset);
}

#[test]
fn delta_cost_follows_changes_not_length() {
    let mut store = filled(20_000);
    let seen = store.revision();

    store.update("r19999", note("y"));

    let started = std::time::Instant::now();

    for _ in 0..1_000 {
        let _ = store.delta_since(seen);
    }

    assert!(started.elapsed().as_millis() < 200);
}

#[test]
fn a_page_with_a_repeated_key_inserts_it_once() {
    let mut store = filled(1);
    let seen = store.revision();

    store.prepend(vec![
        ("a".into(), note("1")),
        ("a".into(), note("2")),
        ("b".into(), note("3")),
    ]);

    assert_eq!(store.keys(), ["a", "b", "r0"]);
    assert_eq!(store.delta_since(seen).inserted.len(), 2);
}
