use super::*;
use serde_json::json;

fn facts(name: &str, input: Value) -> ToolFacts {
    tool_facts(name, &input.to_string())
}

fn target_of(name: &str, input: Value) -> Option<String> {
    facts(name, input).target
}

#[test]
fn opencode_names_are_lowercase_with_camel_keys() {
    let edit = facts(
        "edit",
        json!({ "filePath": "/a", "oldString": "x", "newString": "y\nz" }),
    );

    assert_eq!((edit.added, edit.removed), (Some(2), Some(1)));
    assert_eq!(
        facts("bash", json!({ "command": "ls" })).kind,
        ToolKind::Command
    );
    assert_eq!(
        facts("webfetch", json!({ "url": "https://a.dev" })).kind,
        ToolKind::Web
    );
    assert_eq!(facts("todowrite", json!({})).kind, ToolKind::Todo);
    assert_eq!(
        facts("task", json!({ "description": "d" })).kind,
        ToolKind::Agent
    );
}

#[test]
fn pi_tools_use_path_and_text_keys() {
    let edit = facts(
        "edit",
        json!({ "path": "/p", "oldText": "a\nb", "newText": "c" }),
    );

    assert_eq!((edit.added, edit.removed), (Some(1), Some(2)));
    assert_eq!(
        target_of("read", json!({ "path": "/p" })).as_deref(),
        Some("/p")
    );
    assert_eq!(
        facts("find", json!({ "pattern": "*.ts" })).kind,
        ToolKind::Search
    );
    assert_eq!(facts("ls", json!({ "path": "/" })).kind, ToolKind::Read);
}

#[test]
fn cursor_names_after_adapter_mapping() {
    assert_eq!(facts("read", json!({ "path": "a" })).kind, ToolKind::Read);
    assert_eq!(
        facts("search", json!({ "query": "q" })).kind,
        ToolKind::Search
    );
    assert_eq!(facts("createPlan", json!({})).kind, ToolKind::Plan);
}
