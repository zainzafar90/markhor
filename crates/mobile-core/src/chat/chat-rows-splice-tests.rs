use super::*;

fn note(text: &str) -> RowBody {
    RowBody::Notice { text: text.into() }
}

fn store(keys: &[&str]) -> RowStore {
    let mut store = RowStore::default();

    keys.iter().for_each(|key| store.push(key, note("x")));

    store
}

fn wanted(keys: &[&str]) -> Vec<(String, RowBody)> {
    keys.iter()
        .map(|key| ((*key).to_owned(), note("x")))
        .collect()
}

#[test]
fn a_tail_that_only_grows_reports_one_insert() {
    let mut rows = store(&["a", "b"]);
    let seen = rows.revision();

    rows.replace_from(1, wanted(&["b", "c"]));

    let delta = rows.delta_since(seen);

    assert_eq!(delta.inserted.len(), 1);
    assert_eq!(delta.inserted[0].key, "c");
    assert!(delta.updated.is_empty() && delta.removed.is_empty());
}

#[test]
fn a_changed_body_is_an_update_and_a_vanished_row_a_removal() {
    let mut rows = store(&["a", "b", "c"]);
    let seen = rows.revision();
    let mut next = wanted(&["b"]);

    next[0].1 = note("changed");
    rows.replace_from(1, next);

    let delta = rows.delta_since(seen);

    assert_eq!(delta.updated, ["b"]);
    assert_eq!(delta.removed, ["c"]);
    assert_eq!(rows.keys(), ["a", "b"]);
}

#[test]
fn a_row_that_moves_is_removed_and_inserted_at_its_new_place() {
    let mut rows = store(&["a", "b", "c"]);
    let seen = rows.revision();

    rows.replace_from(0, wanted(&["a", "c", "b"]));

    let delta = rows.delta_since(seen);

    assert_eq!(rows.keys(), ["a", "c", "b"]);
    assert!(delta.removed.contains(&"c".to_owned()) || delta.removed.contains(&"b".to_owned()));
    assert_eq!(rows.position("b"), Some(2));
}

#[test]
fn replacing_an_empty_tail_appends() {
    let mut rows = store(&["a"]);

    rows.replace_from(1, wanted(&["b", "c"]));

    assert_eq!(rows.keys(), ["a", "b", "c"]);
    assert_eq!(rows.len(), 3);
}
