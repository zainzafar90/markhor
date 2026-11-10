use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::ids::{ApprovalId, ConversationId};
use markhor_contract::share::ShareItem;
use uuid::Uuid;

use crate::share::item_fixtures::*;

#[test]
fn rewound_turns_never_appear() {
    let mut hidden = user(4, "undone");
    let mut hidden_reply = reply(5, "undone reply");

    hidden.rewound = Some(Uuid::nil());
    hidden_reply.rewound = Some(Uuid::nil());

    let found = items(
        &[user(1, "kept"), reply(2, "ok"), hidden, hidden_reply],
        &request(),
    );

    assert_eq!(kinds(&found), ["user", "agent", "reply"]);
}

#[test]
fn queued_cancelled_and_waiting_messages_never_appear() {
    let blocks = [
        user(1, "sent"),
        user_with(4, "queued", CommandStatus::Queued),
        user_with(5, "cancelled", CommandStatus::Cancelled),
        user_with(6, "waiting steer", CommandStatus::Steering),
        user_with(7, "taken steer", CommandStatus::Delivered),
    ];
    let texts: Vec<String> = items(&blocks, &request())
        .into_iter()
        .filter_map(|item| match item {
            ShareItem::User { text, .. } => Some(text),
            _ => None,
        })
        .collect();

    assert_eq!(texts, ["sent", "taken steer"]);
}

#[test]
fn approvals_and_decisions_never_appear() {
    let approval = block(
        2,
        BlockKind::Approval {
            approval_id: ApprovalId(Uuid::nil()),
            tool_name: "Bash".to_owned(),
            summary: "rm -rf build".to_owned(),
            status: ApprovalStatus::Allowed,
            can_allow_session: false,
            origin: None,
        },
    );
    let found = items(&[user(1, "go"), approval, reply(3, "done")], &request());

    assert_eq!(kinds(&found), ["user", "agent", "reply"]);
}

#[test]
fn a_range_keeps_whole_turns_from_one_message_to_another() {
    let blocks = [
        user(1, "one"),
        reply(2, "r1"),
        user(3, "two"),
        reply(4, "r2"),
        user(5, "three"),
        reply(6, "r3"),
    ];
    let mut ranged = request();

    ranged.from_ordinal = Some(3);
    ranged.to_ordinal = Some(3);

    let texts: Vec<String> = items(&blocks, &ranged)
        .into_iter()
        .filter_map(|item| match item {
            ShareItem::User { text, .. } | ShareItem::Reply { text } => Some(text),
            _ => None,
        })
        .collect();

    assert_eq!(texts, ["two", "r2"]);
}

#[test]
fn a_fork_seam_is_a_plain_line_with_no_id() {
    let source = ConversationId(Uuid::from_u128(77));
    let seam = block(
        2,
        BlockKind::ForkSeam {
            source_conversation_id: source,
            source_title: "Queue work".to_owned(),
        },
    );
    let found = items(&[user(1, "go"), seam], &request());

    assert_eq!(
        found.last(),
        Some(&ShareItem::Notice {
            text: "Forked from Queue work".to_owned()
        })
    );
    assert!(!format!("{found:?}").contains(&source.to_string()));
}
