use super::*;

fn keys(names: &[&str]) -> HashSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn keys_round_trip_per_server() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();

    assert!(load(path, "https://a.test").unwrap().is_empty());
    save(path, "https://a.test", &keys(&["x", "y"])).unwrap();

    assert_eq!(load(path, "https://a.test").unwrap(), keys(&["x", "y"]));
    assert!(load(path, "https://b.test").unwrap().is_empty());
}

#[test]
fn clearing_the_inbox_cache_forgets_the_keys() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();

    save(path, "https://a.test", &keys(&["x"])).unwrap();
    crate::cache::cache_snapshot::clear(path).unwrap();

    assert!(load(path, "https://a.test").unwrap().is_empty());
}
