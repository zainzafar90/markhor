use std::collections::HashMap;

use uuid::Uuid;
use zenro_contract::attachment::{AttachmentKind, AttachmentRef};
use zenro_contract::block::{Block, BlockKind};
use zenro_contract::command::CommandStatus;
use zenro_contract::event::ApprovalStatus;
use zenro_contract::ids::{ApprovalId, AttachmentId, BlockId, CommandId, ConversationId};
use zenro_contract::share::{ShareFormat, ShareInclude, ShareItem, ShareRequest};

use super::*;

fn command(ordinal: u64) -> CommandId {
    CommandId(Uuid::from_u128(u128::from(ordinal)))
}

fn block(ordinal: u64, kind: BlockKind) -> Block {
    Block {
        block_id: BlockId(format!("b:{ordinal}")),
        ordinal,
        command_id: Some(command(ordinal)),
        run_id: None,
        rewound: None,
        kind,
    }
}

fn user_with(ordinal: u64, text: &str, status: CommandStatus) -> Block {
    block(
        ordinal,
        BlockKind::UserText {
            text: text.to_owned(),
            status,
            recovery: None,
            attachments: Vec::new(),
            sent_at: Some("2026-10-26T09:14:00Z".to_owned()),
            bookmarked: false,
        },
    )
}

fn user(ordinal: u64, text: &str) -> Block {
    user_with(ordinal, text, CommandStatus::Completed)
}

fn reply(ordinal: u64, text: &str) -> Block {
    block(
        ordinal,
        BlockKind::AssistantText {
            text: text.to_owned(),
        },
    )
}

fn tool(ordinal: u64) -> Block {
    block(
        ordinal,
        BlockKind::Tool {
            tool_id: format!("t{ordinal}"),
            name: "Bash".to_owned(),
            input_preview: r#"{"command":"pnpm test"}"#.to_owned(),
            input_blob_id: None,
            is_error: Some(true),
            output_preview: Some("FAIL\nExit code 1".to_owned()),
            blob_id: None,
        },
    )
}

fn facts() -> Facts {
    let meta = |agent: &str, model: &str| Meta {
        agent: agent.to_owned(),
        model: model.to_owned(),
    };

    Facts {
        cwd: "/work/app".to_owned(),
        fallback: meta("Claude Code", "default"),
        metas: HashMap::from([(command(1).to_string(), meta("Codex", "gpt-6"))]),
    }
}

fn request() -> ShareRequest {
    ShareRequest {
        format: ShareFormat::Markdown,
        from_ordinal: None,
        to_ordinal: None,
        include: ShareInclude {
            tools: true,
            tool_output: false,
            thinking: false,
            images: false,
            bookmarks: false,
        },
        utc_offset_minutes: 0,
        preview: false,
    }
}

fn items(blocks: &[Block], request: &ShareRequest) -> Vec<ShareItem> {
    build_items(blocks, &facts(), request).unwrap()
}

fn kinds(items: &[ShareItem]) -> Vec<&'static str> {
    items
        .iter()
        .map(|item| match item {
            ShareItem::User { .. } => "user",
            ShareItem::Agent { .. } => "agent",
            ShareItem::Reply { .. } => "reply",
            ShareItem::Tool { .. } => "tool",
            ShareItem::Thinking { .. } => "thinking",
            ShareItem::Notice { .. } => "notice",
        })
        .collect()
}

#[test]
fn a_turn_names_its_agent_and_model_once_before_the_first_answer() {
    let blocks = [
        user(1, "go"),
        reply(2, "a"),
        reply(3, "b"),
        user(4, "again"),
    ];
    let found = items(&blocks, &request());

    assert_eq!(kinds(&found), ["user", "agent", "reply", "reply", "user"]);
    assert_eq!(
        found[1],
        ShareItem::Agent {
            agent: "Codex".to_owned(),
            model: "gpt-6".to_owned()
        }
    );
}

#[test]
fn a_message_without_a_receipt_uses_the_chat_agent() {
    let found = items(&[user(4, "imported"), reply(5, "ok")], &request());

    assert_eq!(
        found[1],
        ShareItem::Agent {
            agent: "Claude Code".to_owned(),
            model: "default".to_owned()
        }
    );
}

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
        },
    );
    let found = items(&[user(1, "go"), approval, reply(3, "done")], &request());

    assert_eq!(kinds(&found), ["user", "agent", "reply"]);
}

#[test]
fn tool_steps_are_one_line_and_their_output_is_left_out_by_default() {
    let found = items(&[user(1, "go"), tool(2)], &request());

    assert_eq!(
        found[2],
        ShareItem::Tool {
            line: "Ran `pnpm test` · exit 1".to_owned(),
            output: None
        }
    );
}

#[test]
fn tool_output_appears_only_when_asked() {
    let mut asked = request();

    asked.include.tool_output = true;

    let found = items(&[user(1, "go"), tool(2)], &asked);

    assert_eq!(
        found[2],
        ShareItem::Tool {
            line: "Ran `pnpm test` · exit 1".to_owned(),
            output: Some("FAIL\nExit code 1".to_owned())
        }
    );
}

#[test]
fn tool_steps_can_be_left_out_and_output_needs_them() {
    let mut off = request();

    off.include.tools = false;

    assert_eq!(kinds(&items(&[user(1, "go"), tool(2)], &off)), ["user"]);

    off.include.tool_output = true;

    assert!(build_items(&[user(1, "go")], &facts(), &off).is_err());
}

#[test]
fn thinking_appears_only_when_asked() {
    let thought = block(
        2,
        BlockKind::Reasoning {
            text: "hmm".to_owned(),
        },
    );
    let mut asked = request();

    assert_eq!(
        kinds(&items(&[user(1, "go"), thought.clone()], &asked)),
        ["user"]
    );

    asked.include.thinking = true;

    assert_eq!(
        kinds(&items(&[user(1, "go"), thought], &asked)),
        ["user", "agent", "thinking"]
    );
}

#[test]
fn only_image_names_are_listed_and_only_when_asked() {
    let mut with_files = user(1, "look");
    let attachment = |name: &str, kind| AttachmentRef {
        attachment_id: AttachmentId(Uuid::nil()),
        name: name.to_owned(),
        mime: "x/y".to_owned(),
        kind,
        size: 1,
        width: None,
        height: None,
        thumbnail: false,
    };

    if let BlockKind::UserText { attachments, .. } = &mut with_files.kind {
        *attachments = vec![
            attachment("trace.png", AttachmentKind::Image),
            attachment("notes.txt", AttachmentKind::File),
        ];
    }

    let names = |found: &[ShareItem]| match &found[0] {
        ShareItem::User { attachments, .. } => attachments.clone(),
        other => panic!("not a user item: {other:?}"),
    };
    let mut asked = request();

    assert!(names(&items(std::slice::from_ref(&with_files), &asked)).is_empty());

    asked.include.images = true;

    assert_eq!(names(&items(&[with_files], &asked)), ["trace.png"]);
}

#[test]
fn a_bookmark_shows_as_a_star_only_when_asked() {
    let mut marked = user(1, "keep");

    if let BlockKind::UserText { bookmarked, .. } = &mut marked.kind {
        *bookmarked = true;
    }

    let starred = |found: &[ShareItem]| matches!(found[0], ShareItem::User { starred: true, .. });
    let mut asked = request();

    assert!(!starred(&items(std::slice::from_ref(&marked), &asked)));

    asked.include.bookmarks = true;

    assert!(starred(&items(&[marked], &asked)));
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

#[test]
fn a_message_time_is_written_in_the_readers_zone() {
    let mut zoned = request();

    zoned.utc_offset_minutes = -300;

    let found = items(&[user(1, "go")], &zoned);

    assert!(matches!(
        &found[0],
        ShareItem::User { time: Some(time), .. } if time == "2026-10-26 04:14"
    ));
}
