use uuid::Uuid;
use zenro_contract::attachment::{AttachmentKind, AttachmentRef};
use zenro_contract::block::BlockKind;
use zenro_contract::ids::AttachmentId;
use zenro_contract::share::ShareItem;

use crate::share::item_fixtures::*;
use crate::share::items::build_items;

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
fn a_message_time_is_written_in_the_readers_zone() {
    let mut zoned = request();

    zoned.utc_offset_minutes = -300;

    let found = items(&[user(1, "go")], &zoned);

    assert!(matches!(
        &found[0],
        ShareItem::User { time: Some(time), .. } if time == "2026-10-26 04:14"
    ));
}

#[test]
fn an_agent_switch_reads_as_a_notice_naming_the_new_agent_and_model() {
    use zenro_contract::handoff::{HandoffFacts, SwitchKind};
    use zenro_contract::harness::Harness;

    let divider = block(
        2,
        BlockKind::AgentSwitch {
            facts: HandoffFacts {
                agent: Harness::Codex,
                acp_agent: None,
                model: "gpt-5.5".to_owned(),
                switch_kind: SwitchKind::Switched,
                brief_tokens: Some(100),
                brief_blob_id: None,
                mode_note: None,
                moved_from: None,
            },
        },
    );
    let found = items(&[user(1, "go"), divider], &request());

    assert!(matches!(
        found.last(),
        Some(ShareItem::Notice { text }) if text == "Switched to Codex · gpt-5.5"
    ));
}
