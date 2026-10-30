use super::*;

fn keys(names: &[&str]) -> HashSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn keys_round_trip_per_pairing_and_a_missing_baseline_is_not_an_empty_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();

    assert_eq!(load(path, "a").unwrap(), None);
    save(path, "a", &keys(&[])).unwrap();
    assert_eq!(load(path, "a").unwrap(), Some(keys(&[])));
    save(path, "a", &keys(&["x", "y"])).unwrap();

    assert_eq!(load(path, "a").unwrap(), Some(keys(&["x", "y"])));
    assert_eq!(load(path, "b").unwrap(), None);
}

#[test]
fn clearing_the_inbox_cache_forgets_the_keys() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();

    save(path, "a", &keys(&["x"])).unwrap();
    crate::cache::cache_snapshot::clear(path).unwrap();

    assert_eq!(load(path, "a").unwrap(), None);
}
