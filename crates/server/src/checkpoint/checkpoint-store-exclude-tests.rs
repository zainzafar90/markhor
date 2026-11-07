use std::io;
use std::path::Path;

use markhor_contract::ids::ProjectId;

use crate::checkpoint::store::ProjectStore;

fn prepared(root: &Path, exclude: &Path) -> (ProjectStore, io::Result<()>) {
    let store = ProjectStore::new(root, ProjectId::new_v7());
    let objects = root.join("objects");

    std::fs::create_dir_all(&objects).unwrap();

    let result = store.prepare(&objects, exclude);

    (store, result)
}

#[test]
fn an_unreadable_user_exclude_fails_and_keeps_the_stored_exclude() {
    let dir = tempfile::tempdir().unwrap();
    let user = dir.path().join("exclude");

    std::fs::write(&user, "secret.txt\n").unwrap();

    let (store, first) = prepared(dir.path(), &user);
    let stored = store.dir().join("info/exclude");

    first.unwrap();

    let before = std::fs::read_to_string(&stored).unwrap();

    std::fs::remove_file(&user).unwrap();
    std::fs::create_dir(&user).unwrap();

    assert!(store.prepare(&dir.path().join("objects"), &user).is_err());
    assert_eq!(std::fs::read_to_string(&stored).unwrap(), before);
    assert!(before.contains("secret.txt"));
}

#[test]
fn an_absent_user_exclude_still_creates_the_stored_exclude() {
    let dir = tempfile::tempdir().unwrap();
    let (store, result) = prepared(dir.path(), &dir.path().join("absent"));

    result.unwrap();

    let stored = std::fs::read_to_string(store.dir().join("info/exclude")).unwrap();

    assert!(stored.contains(".markhor-worktrees/"));
}
