use super::*;

#[test]
fn ids_survive_a_new_store_and_stay_with_their_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap().to_owned();

    RetriedStore::new(path.clone()).add("a", "x").unwrap();

    let again = RetriedStore::new(path);

    assert!(again.load("a").unwrap().contains("x"));
    assert!(again.load("b").unwrap().is_empty());
}

#[test]
fn the_oldest_ids_fall_off_past_the_cap() {
    let dir = tempfile::tempdir().unwrap();
    let store = RetriedStore::new(dir.path().to_str().unwrap().to_owned());

    for at in 0..CAP + 5 {
        store.add("a", &at.to_string()).unwrap();
    }

    let kept = store.load("a").unwrap();

    assert_eq!(kept.len(), CAP);
    assert!(!kept.contains("0"));
    assert!(kept.contains(&(CAP + 4).to_string()));
}
