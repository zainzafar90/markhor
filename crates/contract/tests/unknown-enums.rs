#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::PathBuf;

use markhor_contract::block::{AttentionKind, ConversationList, ConversationStatus};
use markhor_contract::conversation_outcome::PendingAsk;
use serde_json::{Value, json};

fn list_fixture() -> Value {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/conversation-list-outcome.json");

    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn a_newer_servers_enum_values_do_not_break_the_conversation_list() {
    let mut body = list_fixture();
    let chat = &mut body["conversations"][0];

    chat["status"] = json!("snoozing");
    chat["attention"] = json!("billing");
    chat["pending_ask"] = json!({ "kind": "form", "summary": "Fill in a form" });

    let list: ConversationList = serde_json::from_value(body).unwrap();
    let chat = &list.conversations[0];

    assert_eq!(chat.status, ConversationStatus::Unknown);
    assert_eq!(chat.attention, Some(AttentionKind::Unknown));
    assert_eq!(chat.pending_ask, Some(PendingAsk::Unknown));
}

#[test]
fn the_known_values_still_read_as_themselves() {
    let list: ConversationList = serde_json::from_value(list_fixture()).unwrap();

    assert_eq!(list.conversations[0].status, ConversationStatus::Running);
    assert!(matches!(
        list.conversations[1].pending_ask,
        Some(PendingAsk::Question { .. })
    ));
}
