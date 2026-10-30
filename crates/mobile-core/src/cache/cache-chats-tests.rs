use markhor_contract::block::{Block, BlockKind};
use markhor_contract::ids::BlockId;

use super::*;

fn entry(chat: &str, blocks: usize) -> ChatEntry {
    ChatEntry {
        conversation_id: chat.to_owned(),
        journal_generation: 1,
        seq: 9,
        next_before: Some(3),
        blocks: (0..blocks)
            .map(|n| Block {
                block_id: BlockId(format!("b{n}")),
                ordinal: n as u64 + 1,
                command_id: None,
                run_id: None,
                rewound: None,
                kind: BlockKind::Notice { text: "x".into() },
            })
            .collect(),
    }
}

fn store() -> (tempfile::TempDir, String, ChatCache) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_str().unwrap().to_owned();
    let cache = ChatCache::new(path.clone());

    cache.begin(1);

    (dir, path, cache)
}

#[test]
fn only_the_newest_hundred_blocks_and_thirty_chats_are_kept() {
    let (_guard, path, cache) = store();

    for n in 0..35 {
        cache
            .save(1, "https://a.test", entry(&format!("c{n}"), 150))
            .unwrap();
    }

    let again = ChatCache::new(path);

    again.begin(1);
    assert!(again.load("https://a.test", "c0").unwrap().is_none());

    let kept = again.load("https://a.test", "c34").unwrap().unwrap();

    assert_eq!(kept.blocks.len(), MAX_BLOCKS);
    assert_eq!(kept.blocks[0].block_id.0, "b50");
}

#[test]
fn a_write_from_an_old_pairing_is_dropped_and_clear_wipes_the_file() {
    let (guard, _path, cache) = store();

    assert!(cache.save(1, "https://a.test", entry("c1", 3)).unwrap());
    cache.clear(2).unwrap();
    assert!(!guard.path().join(FILE).exists());
    assert!(!cache.save(1, "https://a.test", entry("c1", 3)).unwrap());
    assert!(cache.load("https://a.test", "c1").unwrap().is_none());
}

#[test]
fn another_server_never_reads_this_servers_blocks() {
    let (_guard, path, cache) = store();

    cache.save(1, "https://a.test", entry("c1", 3)).unwrap();

    let other = ChatCache::new(path);

    other.begin(1);
    assert!(other.load("https://b.test", "c1").unwrap().is_none());
}

#[test]
fn a_book_loaded_for_one_server_is_never_shown_for_another() {
    let (_guard, _path, cache) = store();

    cache.save(1, "https://a.test", entry("c1", 3)).unwrap();

    assert!(cache.load("https://b.test", "c1").unwrap().is_none());
    assert!(cache.load("https://a.test", "c1").unwrap().is_some());
}
