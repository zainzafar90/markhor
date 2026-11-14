use std::collections::{HashMap, HashSet};

use markhor_contract::block::{Block, BlockKind};
use markhor_contract::ids::BlockId;

use super::*;
use crate::chat::chat_project::{Env, project};
use crate::chat::chat_rows::RowStore;

fn notice(id: &str, text: &str) -> Block {
    Block {
        block_id: BlockId(id.to_owned()),
        ordinal: 1,
        command_id: None,
        run_id: None,
        rewound: None,
        kind: BlockKind::Notice {
            text: text.to_owned(),
        },
    }
}

fn reply(id: &str) -> Block {
    Block {
        kind: BlockKind::AssistantText {
            text: "done".to_owned(),
        },
        ..notice(id, "")
    }
}

fn rows(blocks: &[Block]) -> Vec<RowBody> {
    let (mut streams, retried, mut store) = (HashMap::new(), HashSet::new(), RowStore::default());
    let mut env = Env {
        chat: "c",
        streaming: None,
        streams: &mut streams,
        retried: &retried,
        rows: &mut store,
    };

    project(blocks.iter(), &mut env)
        .into_iter()
        .map(|row| row.body)
        .collect()
}

#[test]
fn only_used_lines_parse() {
    assert_eq!(parse_parked("Used Bash: ls -la"), Some(("Bash", "ls -la")));
    assert_eq!(parse_parked("Used Task"), Some(("Task", "")));
    assert_eq!(parse_parked("Used the stairs"), None);
    assert_eq!(parse_parked("Queue resumed"), None);
    assert_eq!(parse_parked("Used : x"), None);
}

#[test]
fn consecutive_lines_fold_into_one_counted_group() {
    let blocks = [
        notice("wake:1", "Used Bash: ls"),
        notice("wake:2", "Used Read: /a.png"),
        notice("wake:3", "Used Read: /b.png"),
        notice("wake:4", "Used Mystery"),
    ];
    let folded = rows(&blocks);

    assert_eq!(folded.len(), 1);
    assert!(matches!(
        &folded[0],
        RowBody::ToolGroup { title, tools, running: false, .. }
            if title == "Ran 1 command, read 2 files, used a tool" && tools.len() == 4
    ));
}

#[test]
fn a_reply_or_unparsed_notice_splits_the_run() {
    let blocks = [
        notice("wake:1", "Used Bash: ls"),
        reply("wake:2"),
        notice("wake:3", "Used Read: a"),
        notice("wake:4", "Queue resumed"),
    ];
    let folded = rows(&blocks);

    assert_eq!(folded.len(), 4);
    assert!(matches!(&folded[1], RowBody::Assistant { .. }));
    assert!(matches!(&folded[3], RowBody::Notice { .. }));
}
