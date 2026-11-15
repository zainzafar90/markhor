use markhor_contract::block::{AttentionKind, ConversationStatus};
use serde::Deserialize;

use super::*;
use crate::inbox::inbox_kit::{MINUTE, NOW, chat, unread};
use crate::inbox::inbox_marks::is_live;

/* the web tests read the same file */
const VECTORS: &str = include_str!("inbox-shelf-vectors.json");

#[derive(Deserialize)]
struct Vector {
    name: String,
    quiet_minutes: i64,
    status: String,
    unread: bool,
    pinned: bool,
    kept: bool,
    open_pr: bool,
    after: String,
    keep_open_prs: bool,
    shelved: bool,
}

fn chat_of(vector: &Vector) -> ConversationSummary {
    let mut item = if vector.unread {
        unread(vector.quiet_minutes)
    } else {
        chat(vector.quiet_minutes)
    };

    match vector.status.as_str() {
        "running" => item.status = ConversationStatus::Running,
        "needs_you" => {
            item.status = ConversationStatus::NeedsAttention;
            item.attention = Some(AttentionKind::Approval);
        }
        _ => {}
    }

    item.marks.pinned = vector.pinned;
    item.open_pr = vector.open_pr;

    item
}

fn rule_of(vector: &Vector, item: &ConversationSummary) -> ShelfRule {
    ShelfRule {
        after_days: vector.after.parse().ok(),
        keep_open_prs: vector.keep_open_prs,
        kept_chats: if vector.kept {
            vec![item.conversation_id.to_string()]
        } else {
            Vec::new()
        },
    }
}

#[test]
fn every_shared_vector_gives_the_same_answer_as_the_web() {
    let vectors: Vec<Vector> = serde_json::from_str(VECTORS).unwrap();

    assert!(vectors.len() >= 19);

    for vector in &vectors {
        let item = chat_of(vector);
        let rule = rule_of(vector, &item);

        assert_eq!(
            shelves_when_quiet(&item, NOW, &rule),
            vector.shelved,
            "{}",
            vector.name
        );
        assert_eq!(
            is_live(&item, NOW, &rule),
            !vector.shelved,
            "live: {}",
            vector.name
        );
    }
}

#[test]
fn the_default_rule_is_three_days_with_open_prs_kept() {
    let rule = ShelfRule::default();

    assert_eq!(rule.after_days, Some(3));
    assert!(rule.keep_open_prs);
    assert!(rule.kept_chats.is_empty());
    assert_eq!(rule.after_ms(), Some(3 * 24 * 60 * MINUTE));
}

#[test]
fn a_garbled_activity_time_is_never_shelved() {
    let mut garbled = chat(5);

    garbled.last_activity_at = "not a date".into();

    assert!(!shelves_when_quiet(&garbled, NOW, &ShelfRule::default()));
}
