use std::collections::{HashMap, HashSet};

use super::show_test_kit::{NEXT, SHOW, ended, shown, tool};
use crate::chat::chat_project::{Env, Projected, project};
use crate::chat::chat_rows::RowStore;
use crate::ffi::ffi_records_chat::RowBody;
use markhor_contract::block::Block;

const ONE: &str = r#"[{"path":"a.png","size":5,"kind":"image"}]"#;

fn rows(blocks: &[Block]) -> Vec<Projected> {
    let (mut streams, retried, mut store) = (HashMap::new(), HashSet::new(), RowStore::default());
    let mut env = Env {
        chat: "c",
        streaming: None,
        streams: &mut streams,
        retried: &retried,
        rows: &mut store,
    };

    project(blocks.iter(), &mut env)
}

#[test]
fn a_card_stands_alone_between_tool_groups_even_when_the_turn_ended() {
    let blocks = [
        tool("t1", 1, 1, "Read", Some("ok")),
        tool("s1", 2, 1, SHOW, Some(&shown(ONE))),
        tool("t2", 3, 1, "Bash", Some("ok")),
        ended(4, 1, "completed"),
    ];
    let shape: Vec<&str> = rows(&blocks)
        .iter()
        .map(|row| match row.body {
            RowBody::ToolGroup { .. } => "group",
            RowBody::FileCard { .. } => "card",
            RowBody::RunEnd { .. } => "end",
            _ => "other",
        })
        .collect();

    assert_eq!(shape, ["group", "card", "group", "end"]);
}

#[test]
fn an_unreadable_card_folds_into_the_group() {
    let blocks = [
        tool("t1", 1, 1, "Read", Some("ok")),
        tool("s1", 2, 1, SHOW, Some("cut")),
    ];
    let projected = rows(&blocks);

    assert_eq!(projected.len(), 1);
    assert_eq!(projected[0].members, ["t1", "s1"]);
}

#[test]
fn a_next_step_is_its_own_row_with_the_block_key() {
    let blocks = [tool("n1", 1, 1, NEXT, Some(r#"{"recap":"Done"}"#))];
    let projected = rows(&blocks);

    assert_eq!(projected[0].key, "n1");
    assert!(matches!(projected[0].body, RowBody::NextStep { .. }));
}
