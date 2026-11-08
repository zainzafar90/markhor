#![allow(clippy::unwrap_used, clippy::expect_used)]

use markhor_contract::todo_list::{TodoItem, TodoStatus};
use serde_json::json;

use crate::todo::parse::{ITEM_CHARS, TodoTool, plan_explanation, snapshot, todo_tool};
use crate::todo::tasks::{task_created, task_listed, task_updated};

fn texts(items: &[TodoItem]) -> Vec<(&str, TodoStatus)> {
    items
        .iter()
        .map(|item| (item.text.as_str(), item.status))
        .collect()
}

#[test]
fn tools_map_by_exact_name_not_by_write_in_the_name() {
    assert_eq!(todo_tool("TodoWrite"), Some(TodoTool::Snapshot));
    assert_eq!(todo_tool("todowrite"), Some(TodoTool::Snapshot));
    assert_eq!(todo_tool("update_plan"), Some(TodoTool::Snapshot));
    assert_eq!(todo_tool("TaskUpdate"), Some(TodoTool::TaskUpdate));
    assert_eq!(todo_tool("write"), None);
    assert_eq!(todo_tool("Write"), None);
}

#[test]
fn a_claude_todo_write_keeps_order_and_status() {
    let input = json!({ "todos": [
        { "content": "Read", "status": "completed", "activeForm": "Reading" },
        { "content": "Fix", "status": "in_progress", "activeForm": "Fixing" },
        { "content": "Test", "status": "pending", "activeForm": "Testing" },
    ]});
    let items = snapshot(&input.to_string()).unwrap();

    assert_eq!(
        texts(&items),
        [
            ("Read", TodoStatus::Completed),
            ("Fix", TodoStatus::InProgress),
            ("Test", TodoStatus::Pending),
        ]
    );
}

#[test]
fn a_codex_plan_keeps_its_in_progress_step() {
    let input = json!({ "explanation": null, "plan": [
        { "step": "Plan", "status": "completed" },
        { "step": "Build", "status": "inProgress" },
    ]});

    assert_eq!(
        texts(&snapshot(&input.to_string()).unwrap()),
        [
            ("Plan", TodoStatus::Completed),
            ("Build", TodoStatus::InProgress)
        ]
    );
}

#[test]
fn opencode_cancelled_and_unknown_statuses_read_as_pending() {
    let input = json!({ "todos": [
        { "content": "Old idea", "status": "cancelled", "priority": "low", "id": "1" },
        { "content": "Odd", "status": "blocked", "priority": "high", "id": "2" },
    ]});
    let items = snapshot(&input.to_string()).unwrap();

    assert!(items.iter().all(|item| item.status == TodoStatus::Pending));
    assert_eq!(items.len(), 2);
}

#[test]
fn empty_texts_are_skipped_and_huge_texts_are_clipped() {
    let input = json!({ "todos": [
        { "content": "  ", "status": "pending" },
        { "content": "x".repeat(1_000_000), "status": "pending" },
    ]});
    let items = snapshot(&input.to_string()).unwrap();

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].text.chars().count(), ITEM_CHARS);
}

#[test]
fn an_empty_snapshot_clears_and_a_broken_one_is_not_a_list() {
    assert_eq!(snapshot(r#"{"todos":[]}"#), Some(Vec::new()));
    assert_eq!(snapshot(r#"{"todos":[{"content":"cut"#), None);
    assert_eq!(snapshot(r#"{"todos":"nope"}"#), None);
    assert_eq!(snapshot(r#"{"path":"/x"}"#), None);
}

#[test]
fn task_tools_build_create_update_and_delete() {
    let created = task_created(
        r#"{"subject":"Write tests"}"#,
        "Task #1 created successfully: Write tests",
        &[],
    )
    .unwrap();
    let created =
        task_created(r#"{"subject":"Ship"}"#, r#"{"task":{"id":"2"}}"#, &created).unwrap();
    let updated = task_updated(
        r#"{"taskId":"1","status":"in_progress"}"#,
        "Updated task #1 status",
        &created,
    )
    .unwrap();
    let deleted = task_updated(
        r#"{"taskId":"2","status":"deleted"}"#,
        "Updated task #2",
        &updated,
    )
    .unwrap();

    assert_eq!(
        texts(&updated),
        [
            ("Write tests", TodoStatus::InProgress),
            ("Ship", TodoStatus::Pending)
        ]
    );
    assert_eq!(texts(&deleted), [("Write tests", TodoStatus::InProgress)]);
}

#[test]
fn a_failed_or_unknown_task_update_changes_nothing() {
    let items = task_created("{}", "Task #1 created successfully: A", &[]).unwrap();

    assert_eq!(
        task_updated(
            r#"{"taskId":"9","status":"completed"}"#,
            "Updated task #9",
            &items
        ),
        None
    );
    assert_eq!(
        task_updated(r#"{"taskId":"1"}"#, r#"{"success":false}"#, &items),
        None
    );
    assert_eq!(
        task_updated(r#"{"taskId":"1"}"#, "Task not found", &items),
        None
    );
}

#[test]
fn task_list_replaces_the_whole_map() {
    let listed = task_listed(r#"{"tasks":[{"id":"4","subject":"Only","status":"completed"}]}"#);
    let text = task_listed("#1 [pending] First\n#2 [in_progress] Second");

    assert_eq!(texts(&listed.unwrap()), [("Only", TodoStatus::Completed)]);
    assert_eq!(
        texts(&text.unwrap()),
        [
            ("First", TodoStatus::Pending),
            ("Second", TodoStatus::InProgress)
        ]
    );
    assert_eq!(task_listed("something else"), None);
}

#[test]
fn claudes_empty_task_list_clears_the_list() {
    assert_eq!(task_listed("No tasks found"), Some(Vec::new()));
    assert_eq!(task_listed("No tasks found\n"), Some(Vec::new()));
}

#[test]
fn a_codex_plan_explanation_is_trimmed_clipped_and_optional() {
    let said = |input: serde_json::Value| plan_explanation(&input.to_string());

    assert_eq!(
        said(json!({ "explanation": "  Parser first  ", "plan": [] })),
        Some("Parser first".to_owned())
    );
    assert_eq!(
        said(json!({ "explanation": "x".repeat(ITEM_CHARS + 50), "plan": [] }))
            .map(|text| text.chars().count()),
        Some(ITEM_CHARS)
    );
    assert_eq!(said(json!({ "explanation": null, "plan": [] })), None);
    assert_eq!(said(json!({ "explanation": "  ", "plan": [] })), None);
    assert_eq!(said(json!({ "todos": [] })), None);
}
