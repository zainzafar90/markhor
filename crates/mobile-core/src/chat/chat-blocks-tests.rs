use zenro_contract::block::{Block, BlockKind};
use zenro_contract::ids::BlockId;

use super::*;

fn block(id: &str, ordinal: u64) -> Block {
    Block {
        block_id: BlockId(id.to_owned()),
        ordinal,
        command_id: None,
        run_id: None,
        rewound: None,
        kind: BlockKind::Notice {
            text: id.to_owned(),
        },
    }
}

#[test]
fn an_upsert_with_a_new_ordinal_frees_the_old_slot() {
    let mut index = BlockIndex::default();

    index.upsert(block("a", 1));
    index.upsert(block("b", 2));

    assert_eq!(index.upsert(block("a", 3)), Some(1));
    assert_eq!(index.next_ordinal(), 4);
    assert_eq!(
        index
            .ordered()
            .map(|each| each.block_id.0.as_str())
            .collect::<Vec<_>>(),
        ["b", "a"]
    );
    assert_eq!(
        index.before(3).map(|each| each.block_id.0.as_str()),
        Some("b")
    );
}

#[test]
fn the_same_block_twice_is_one_block() {
    let mut index = BlockIndex::default();

    index.upsert(block("a", 1));
    index.upsert(block("a", 1));

    assert_eq!(index.len(), 1);
}
