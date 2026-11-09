use markhor_contract::block::BlockKind;
use serde_json::json;

use super::tests::{CMD, CMD2, RUN, accepted, apply, envelope};
use super::*;

#[test]
fn a_question_adds_a_pending_block_that_its_answer_resolves() {
    let mut index = BlockIndex::default();
    let id = "01920000-0000-7000-8000-0000000000f1";
    let asked = json!({"question_id": id, "questions": [{"id": "q", "header": "h", "question": "?", "options": [], "multi_select": false, "allow_other": true}]});

    apply(&mut index, &envelope(1, None, "run.question_asked", asked));

    let answered = json!({"question_id": id, "status": "answered", "answers": [{"question_id": "q", "labels": ["a"], "other": null}]});

    assert_eq!(
        apply(
            &mut index,
            &envelope(2, None, "run.question_answered", answered)
        )
        .len(),
        1
    );
}

#[test]
fn a_rewind_folds_later_blocks_but_keeps_queued_messages_and_undo_restores() {
    let mut index = BlockIndex::default();
    let rewind = "01920000-0000-7000-8000-0000000000e1";

    apply(&mut index, &accepted(1, CMD, "queue_next", "a"));

    apply(
        &mut index,
        &envelope(
            2,
            Some(CMD),
            "run.started",
            json!({"native_session_id": "s", "model": "m"}),
        ),
    );

    apply(&mut index, &accepted(3, CMD2, "queue_next", "queued"));

    let from = index.get(&format!("cmd:{CMD}")).unwrap().ordinal;
    let data = json!({"rewind_id": rewind, "drops_run": RUN, "from_ordinal": from, "turns": 1, "restore_id": null, "files_restored": 0});

    apply(&mut index, &envelope(4, None, "conversation.rewound", data));
    assert!(index.get(&format!("cmd:{CMD}")).unwrap().rewound.is_some());
    assert!(index.get(&format!("cmd:{CMD2}")).unwrap().rewound.is_none());

    apply(
        &mut index,
        &envelope(
            5,
            None,
            "conversation.rewind_undone",
            json!({"rewind_id": rewind}),
        ),
    );

    assert!(index.ordered().all(|block| block.rewound.is_none()));
}

#[test]
fn bookmarks_compaction_folder_import_and_parked_reply() {
    let mut index = BlockIndex::default();

    apply(&mut index, &accepted(1, CMD, "queue_next", "a"));

    assert_eq!(
        apply(
            &mut index,
            &envelope(
                2,
                None,
                "message.bookmarked",
                json!({"block_id": format!("cmd:{CMD}"), "bookmarked": true})
            )
        )
        .len(),
        1
    );

    assert!(
        apply(
            &mut index,
            &envelope(
                3,
                None,
                "message.bookmarked",
                json!({"block_id": "cmd:missing", "bookmarked": true})
            )
        )
        .is_empty()
    );

    let compact = envelope(
        4,
        None,
        "run.compacted",
        json!({"block_id": "cmp:1", "before_tokens": 9, "after_tokens": 3}),
    );

    assert_eq!(apply(&mut index, &compact).len(), 1);
    assert!(apply(&mut index, &compact).is_empty());

    apply(
        &mut index,
        &envelope(
            5,
            None,
            "conversation.folder_changed",
            json!({"previous_cwd": "/a", "cwd": "/b", "worktree_id": null}),
        ),
    );

    apply(
        &mut index,
        &envelope(
            6,
            None,
            "conversation.message_imported",
            json!({"block_id": "imp:1", "role": "user", "text": "old"}),
        ),
    );

    apply(
        &mut index,
        &envelope(
            7,
            None,
            "conversation.parked_reply",
            json!({"block_id": "wake:1", "text": "woke"}),
        ),
    );

    assert!(
        matches!(&index.get("folder:5").unwrap().kind, BlockKind::Notice { text } if text == "Moved from /a to /b")
    );

    assert!(matches!(
        index.get("imp:1").unwrap().kind,
        BlockKind::UserText { .. }
    ));

    assert!(matches!(
        index.get("wake:1").unwrap().kind,
        BlockKind::AssistantText { .. }
    ));
}

#[test]
fn an_interrupted_rewind_folds_to_a_notice_once() {
    let mut index = BlockIndex::default();
    let event = envelope(
        3,
        None,
        "conversation.rewind_interrupted",
        json!({"restore_id": "01920000-0000-7000-8000-00000000f001"}),
    );

    assert_eq!(apply(&mut index, &event).len(), 1);
    assert!(apply(&mut index, &event).is_empty());
    assert!(matches!(
        &index.get("rewind-interrupted:3").unwrap().kind,
        BlockKind::Notice { text } if text == markhor_contract::rewind::REWIND_INTERRUPTED_TEXT
    ));
}

#[test]
fn a_parked_tool_call_is_a_notice_block() {
    let mut index = BlockIndex::default();

    apply(
        &mut index,
        &envelope(
            3,
            None,
            "conversation.parked_tool",
            json!({"block_id": "wake:2", "text": "Used Bash: ls"}),
        ),
    );

    let block = index.get("wake:2").unwrap();

    assert!(matches!(&block.kind, BlockKind::Notice { text } if text == "Used Bash: ls"));
}
