use super::show_closing::closing_box;
use super::show_command_id::reply_command_id;
use super::show_test_kit::{NEXT, ended, tool, user};

const STEP: &str = r#"{"recap":"All green","question":"Merge it?","replies":["Merge","Wait"]}"#;

#[test]
fn a_completed_turn_with_a_next_step_opens_the_box() {
    let blocks = [tool("n1", 1, 1, NEXT, Some(STEP)), ended(2, 1, "completed")];
    let closing = closing_box(blocks.iter()).unwrap();

    assert_eq!(closing.recap, "All green");
    assert_eq!(closing.question.as_deref(), Some("Merge it?"));
    assert_eq!(closing.replies[1].text, "Wait");
    assert_eq!(closing.replies[1].command_id, reply_command_id("n1", 1));
}

#[test]
fn the_last_call_wins() {
    let blocks = [
        tool("n1", 1, 1, NEXT, Some(STEP)),
        tool("n2", 2, 1, NEXT, Some(r#"{"recap":"Second"}"#)),
        ended(3, 1, "completed"),
    ];
    let closing = closing_box(blocks.iter()).unwrap();

    assert_eq!(closing.block_id, "n2");
    assert!(closing.replies.is_empty());
}

#[test]
fn an_unreadable_last_call_shows_nothing() {
    let blocks = [
        tool("n1", 1, 1, NEXT, Some(STEP)),
        tool("n2", 2, 1, NEXT, Some("cut")),
        ended(3, 1, "completed"),
    ];

    assert!(closing_box(blocks.iter()).is_none());
}

#[test]
fn only_a_completed_newest_turn_counts() {
    for status in ["failed", "interrupted"] {
        let blocks = [tool("n1", 1, 1, NEXT, Some(STEP)), ended(2, 1, status)];

        assert!(closing_box(blocks.iter()).is_none(), "{status}");
    }

    let newer = [
        tool("n1", 1, 1, NEXT, Some(STEP)),
        ended(2, 1, "completed"),
        ended(3, 2, "completed"),
    ];

    assert!(closing_box(newer.iter()).is_none());
}

#[test]
fn anything_sent_after_it_hides_the_box() {
    let blocks = [
        tool("n1", 1, 1, NEXT, Some(STEP)),
        ended(2, 1, "completed"),
        user(3),
    ];

    assert!(closing_box(blocks.iter()).is_none());
}

#[test]
fn a_rewound_block_does_not_count() {
    let mut rewound = tool("n1", 1, 1, NEXT, Some(STEP));

    rewound.rewound = Some(uuid::Uuid::from_u128(9));

    let blocks = [rewound, ended(2, 1, "completed")];

    assert!(closing_box(blocks.iter()).is_none());
}
