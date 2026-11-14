#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::PathBuf;

use markhor_contract::background_task::{BackgroundTaskKind, ShowBackgroundTasks};
use markhor_contract::block::ConversationList;
use serde_json::Value;

fn read_fixture(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(format!("{name}.json"));

    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn an_older_summary_without_task_fields_parses_with_none() {
    let list: ConversationList = serde_json::from_value(read_fixture("conversation-list")).unwrap();

    for chat in list.conversations {
        assert!(chat.background_tasks.is_empty());
        assert_eq!(chat.background_task_count, 0);
    }
}

#[test]
fn a_summary_with_no_tasks_writes_neither_field() {
    let list: ConversationList = serde_json::from_value(read_fixture("conversation-list")).unwrap();
    let written = serde_json::to_value(&list).unwrap();

    for chat in written["conversations"].as_array().unwrap() {
        assert!(chat.get("background_tasks").is_none());
        assert!(chat.get("background_task_count").is_none());
    }
}

#[test]
fn a_listed_task_keeps_its_kind_and_a_count_can_exceed_the_list() {
    let mut body = read_fixture("conversation-list-background");

    body["conversations"][0]["background_task_count"] = Value::from(31);

    let list: ConversationList = serde_json::from_value(body).unwrap();
    let chat = &list.conversations[0];

    assert_eq!(chat.background_tasks[0].kind, BackgroundTaskKind::Command);
    assert_eq!(chat.background_tasks[1].kind, BackgroundTaskKind::Agent);
    assert_eq!(chat.background_task_count, 31);
}

#[test]
fn the_switch_rejects_unknown_agents_and_missing_choices() {
    let mut body = read_fixture("settings-background-tasks");

    body["pi"] = Value::Bool(true);

    assert!(serde_json::from_value::<ShowBackgroundTasks>(body).is_err());

    let mut body = read_fixture("settings-background-tasks");

    body.as_object_mut().unwrap().remove("codex");

    assert!(serde_json::from_value::<ShowBackgroundTasks>(body).is_err());
}
