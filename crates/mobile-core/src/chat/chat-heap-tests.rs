use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use markhor_contract::block::{Block, BlockKind};
use markhor_contract::ids::BlockId;

use crate::chat::chat_blocks::BlockIndex;
use crate::chat::chat_demo::{LAB_ID, Rows};
use crate::chat::chat_rows::RowStore;

thread_local! {
    static LIVE: Cell<isize> = const { Cell::new(0) };
    static BYTES: Cell<usize> = const { Cell::new(0) };
    static CALLS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = LIVE.try_with(|live| live.set(live.get() + layout.size() as isize));
        let _ = BYTES.try_with(|bytes| bytes.set(bytes.get() + layout.size()));
        let _ = CALLS.try_with(|calls| calls.set(calls.get() + 1));

        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        let _ = LIVE.try_with(|live| live.set(live.get() - layout.size() as isize));

        unsafe { System.dealloc(pointer, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn live() -> isize {
    LIVE.with(Cell::get)
}

/* (bytes, calls) allocated on this thread so far */
pub(crate) fn allocated() -> (usize, usize) {
    (BYTES.with(Cell::get), CALLS.with(Cell::get))
}

fn turn_blocks(n: usize) -> Vec<Block> {
    let text = "Done with step. ".repeat(40);
    let block = |id: String, kind| Block {
        block_id: BlockId(id),
        ordinal: 0,
        command_id: None,
        run_id: None,
        rewound: None,
        kind,
    };

    vec![
        block(
            format!("cmd:{n}"),
            BlockKind::Notice {
                text: format!("Turn {n}: tweak the settings screen"),
            },
        ),
        block(format!("txt:{n}"), BlockKind::AssistantText { text }),
        block(
            format!("tool:{n}"),
            BlockKind::Tool {
                tool_id: n.to_string(),
                name: "Bash".into(),
                input_preview: "{\"command\":\"cargo test -p markhor-ui\"}".into(),
                input_blob_id: None,
                is_error: Some(false),
                output_preview: Some("ok".repeat(100)),
                blob_id: None,
                facts: Default::default(),
                images: Vec::new(),
            },
        ),
    ]
}

#[test]
fn six_hundred_turns_of_blocks_and_rows_stay_far_under_thirty_megabytes() {
    let seed = crate::chat::chat_demo::seed(&crate::chat::chat_demo::sample_summary(), true);
    let all: Rows = seed.older.into_iter().flatten().chain(seed.rows).collect();
    let before = live();
    let mut rows = RowStore::default();
    let mut blocks = BlockIndex::default();

    for (key, body) in all {
        rows.push(&key, body);
    }

    for n in 0..600 {
        for mut block in turn_blocks(n) {
            block.ordinal = blocks.next_ordinal();
            blocks.upsert(block);
        }
    }

    let used = live() - before;

    assert!(rows.keys().len() > 1_000);
    assert!(used < 30 * 1024 * 1024, "{used} bytes");
    let _ = LAB_ID;
}
