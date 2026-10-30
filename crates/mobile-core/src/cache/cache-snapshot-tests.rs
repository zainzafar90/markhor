use markhor_contract::block::ConversationList;

use super::*;
use crate::demo::demo_fixtures::{CHATS, load as fixture};

fn snapshot(origin: &str) -> Snapshot {
    let list: ConversationList = fixture("chats", CHATS).unwrap();

    Snapshot {
        origin: origin.to_owned(),
        chats: list.conversations,
        projects: HashMap::from([("p".to_owned(), "markhor".to_owned())]),
    }
}

fn folder() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap().to_owned();

    (dir, path)
}

#[test]
fn a_saved_snapshot_loads_back_whole() {
    let (_guard, dir) = folder();
    let saved = snapshot("https://a.test");

    save(&dir, &saved, "t.tmp").unwrap();

    assert_eq!(load(&dir, "https://a.test").unwrap(), Some(saved));
}

#[test]
fn nothing_saved_is_none_not_an_error() {
    let (_guard, dir) = folder();

    assert_eq!(load(&dir, "https://a.test").unwrap(), None);
}

#[test]
fn another_servers_snapshot_is_deleted_not_shown() {
    let (_guard, dir) = folder();

    save(&dir, &snapshot("https://old.test"), "t.tmp").unwrap();

    assert_eq!(load(&dir, "https://a.test").unwrap(), None);
    assert!(!path_of(&dir).exists());
}

#[test]
fn a_corrupt_file_is_deleted_and_reads_as_empty() {
    let (_guard, dir) = folder();

    std::fs::write(path_of(&dir), "{ torn").unwrap();

    assert_eq!(load(&dir, "https://a.test").unwrap(), None);
    assert!(!path_of(&dir).exists());
}

#[test]
fn clearing_twice_is_fine() {
    let (_guard, dir) = folder();

    save(&dir, &snapshot("https://a.test"), "t.tmp").unwrap();
    clear(&dir).unwrap();
    clear(&dir).unwrap();
}
