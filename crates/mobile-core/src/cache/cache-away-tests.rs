use super::*;
use crate::inbox::inbox_kit::{unread, waiting};

#[test]
fn the_time_and_the_chats_are_read_once_for_their_own_pairing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap();
    let chats = [waiting(4), unread(9)];

    save(path, "a", 42, &chats).unwrap();
    assert_eq!(take(path, "b").unwrap(), None);
    save(path, "a", 42, &chats).unwrap();
    assert_eq!(take(path, "a").unwrap(), Some((42, chats.to_vec())));
    assert_eq!(take(path, "a").unwrap(), None);
}
