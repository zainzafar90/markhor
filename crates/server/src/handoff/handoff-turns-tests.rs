use super::*;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::AttachmentId;
use uuid::Uuid;

use crate::share::item_fixtures::{block, command, reply, tool, user, user_with};

fn scrub() -> Scrub<'static> {
    Scrub {
        cwd: "/work/app",
        home: "/Users/zain",
    }
}

#[test]
fn a_turn_is_its_message_one_line_per_tool_and_its_final_reply() {
    let blocks = vec![
        user(1, "fix the parser"),
        reply(2, "looking"),
        tool(3),
        reply(4, "done, tests pass"),
    ];
    let turns = turn_texts(&blocks, &scrub(), None, 0);

    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].user, "User:\nfix the parser");
    assert_eq!(
        turns[0].answer.as_deref(),
        Some("Steps:\n- Ran `pnpm test` · exit 1\n\nAssistant:\ndone, tests pass")
    );
}

#[test]
fn tool_output_is_never_carried() {
    let blocks = vec![user(1, "run it"), tool(2), reply(3, "failed")];
    let turns = turn_texts(&blocks, &scrub(), None, 0);

    assert!(!turns[0].answer.as_deref().unwrap().contains("FAIL"));
}

#[test]
fn many_tool_calls_collapse_into_a_count() {
    let mut blocks = vec![user(1, "go")];

    blocks.extend((2..30).map(tool));

    let answer = turn_texts(&blocks, &scrub(), None, 0)[0]
        .answer
        .clone()
        .unwrap();

    assert_eq!(answer.matches("- Ran").count(), MAX_STEPS);
    assert!(answer.ends_with("- … and 16 more steps"));
}

#[test]
fn a_secret_in_a_message_or_reply_is_hidden() {
    let blocks = vec![
        user(
            1,
            "my key is sk-ant-api03-abcdefghijklmnopqrstuvwxyz0123456789",
        ),
        reply(2, "token ghp_abcdefghijklmnopqrstuvwxyz0123456789 saved"),
    ];
    let turns = turn_texts(&blocks, &scrub(), None, 0);
    let joined = format!("{} {}", turns[0].user, turns[0].answer.clone().unwrap());

    assert!(!joined.contains("abcdefghijklmnopqrstuvwxyz0123456789"));
}

#[test]
fn the_home_folder_is_shortened() {
    let blocks = vec![user(1, "look at /Users/zain/notes.md")];

    assert_eq!(
        turn_texts(&blocks, &scrub(), None, 0)[0].user,
        "User:\nlook at ~/notes.md"
    );
}

#[test]
fn only_turns_after_the_ordinal_are_a_delta() {
    let blocks = vec![
        user(1, "old"),
        reply(2, "old reply"),
        user(3, "missed"),
        reply(4, "missed reply"),
    ];
    let turns = turn_texts(&blocks, &scrub(), None, 2);

    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].user, "User:\nmissed");
}

#[test]
fn the_command_being_sent_and_queued_messages_are_not_turns() {
    let blocks = vec![
        user(1, "earlier"),
        reply(2, "answer"),
        user_with(3, "queued", CommandStatus::Queued),
        user_with(4, "sending now", CommandStatus::Completed),
    ];
    let turns = turn_texts(&blocks, &scrub(), Some(command(4)), 0);

    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].user, "User:\nearlier");
}

#[test]
fn a_queued_send_between_a_turn_and_its_late_reply_keeps_the_reply() {
    let blocks = vec![
        user(1, "first"),
        user_with(2, "sending now", CommandStatus::Dispatching),
        reply(3, "late answer to first"),
    ];
    let turns = turn_texts(&blocks, &scrub(), Some(command(2)), 0);

    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].user, "User:\nfirst");
    assert!(
        turns[0]
            .answer
            .as_deref()
            .unwrap()
            .contains("late answer to first")
    );
}

#[test]
fn rewound_blocks_are_not_turns() {
    let mut hidden = user(3, "undone");

    hidden.rewound = Some(Uuid::nil());

    let blocks = vec![user(1, "kept"), reply(2, "ok"), hidden, reply(4, "gone")];
    let turns = turn_texts(&blocks, &scrub(), None, 0);

    assert_eq!(turns.len(), 1);
    assert_eq!(turns[0].user, "User:\nkept");
}

#[test]
fn an_image_is_named_as_not_carried() {
    let image = AttachmentRef {
        attachment_id: AttachmentId(Uuid::nil()),
        name: "shot.png".to_owned(),
        mime: "image/png".to_owned(),
        kind: AttachmentKind::Image,
        size: 10,
        width: None,
        height: None,
        thumbnail: false,
        as_file: false,
    };
    let blocks = vec![block(
        1,
        BlockKind::UserText {
            text: "see this".to_owned(),
            status: CommandStatus::Completed,
            recovery: None,
            attachments: vec![image],
            sent_at: None,
            bookmarked: false,
            ran_by: None,
        },
    )];

    assert_eq!(
        turn_texts(&blocks, &scrub(), None, 0)[0].user,
        "User:\nsee this\n(image not carried: shot.png)"
    );
}

#[test]
fn a_turn_with_no_reply_and_no_steps_has_no_answer() {
    let blocks = vec![user(1, "hello")];

    assert_eq!(turn_texts(&blocks, &scrub(), None, 0)[0].answer, None);
}
