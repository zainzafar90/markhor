use super::*;

#[tokio::test]
async fn the_first_lookup_starts_one_build_and_later_ones_share_it() {
    let dir = crate::files::real_tempdir::real_tempdir();

    std::fs::write(dir.path().join("a.txt"), "needle\n").unwrap();

    let store = IndexStore::default();
    let first = store.lookup(dir.path());
    let second = store.lookup(dir.path());

    let (Lookup::Building(mut waiting), Lookup::Building(_)) = (first, second) else {
        panic!("a new folder starts as building");
    };

    waiting.wait_for(|done| *done).await.unwrap();

    assert!(matches!(store.lookup(dir.path()), Lookup::Ready(_)));
}

#[tokio::test]
async fn an_unreadable_folder_becomes_unavailable_instead_of_retrying_forever() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let gone = dir.path().join("gone");
    let store = IndexStore::default();

    let Lookup::Building(mut waiting) = store.lookup(&gone) else {
        panic!("a new folder starts as building");
    };

    let _ = waiting.wait_for(|done| *done).await;

    assert!(matches!(store.lookup(&gone), Lookup::Unavailable));
}

#[tokio::test]
async fn a_refresh_replaces_the_stored_index_with_one_that_lists_the_new_file() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let store = IndexStore::default();

    std::fs::write(dir.path().join("a.txt"), "one\n").unwrap();

    let Lookup::Building(mut waiting) = store.lookup(dir.path()) else {
        panic!("a new folder starts as building");
    };

    waiting.wait_for(|done| *done).await.unwrap();

    let Lookup::Ready(old) = store.lookup(dir.path()) else {
        panic!("built");
    };

    std::fs::write(dir.path().join("b.txt"), "two\n").unwrap();

    let fresh = store.refresh(dir.path(), old.clone()).await;

    assert_eq!((old.entries.len(), fresh.entries.len()), (1, 2));

    let Lookup::Ready(current) = store.lookup(dir.path()) else {
        panic!("still ready");
    };

    assert_eq!(current.entries.len(), 2);
}

#[tokio::test]
async fn a_run_end_refreshes_a_built_index_in_the_background() {
    let dir = crate::files::real_tempdir::real_tempdir();
    let store = IndexStore::default();

    std::fs::write(dir.path().join("a.txt"), "one\n").unwrap();

    let Lookup::Building(mut waiting) = store.lookup(dir.path()) else {
        panic!("a new folder starts as building");
    };

    waiting.wait_for(|done| *done).await.unwrap();
    std::fs::write(dir.path().join("b.txt"), "two\n").unwrap();
    store.refresh_known(dir.path());

    for _ in 0..100 {
        if matches!(store.lookup(dir.path()), Lookup::Ready(index) if index.entries.len() == 2) {
            return;
        }

        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    panic!("the index never listed the new file");
}
