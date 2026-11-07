use super::*;
use serde_json::json;

fn facts(name: &str, input: Value) -> ToolFacts {
    tool_facts(name, &input.to_string())
}

fn target_of(name: &str, input: Value) -> Option<String> {
    facts(name, input).target
}

#[test]
fn claude_bash_target_is_the_first_line_cut_to_200() {
    let long = format!("echo {}\nsecond", "x".repeat(300));
    let got = facts("Bash", json!({ "command": long }));

    assert_eq!(got.kind, ToolKind::Command);
    assert_eq!(got.target.as_ref().map(String::len), Some(200));
    assert!(!got.target.unwrap_or_default().contains("second"));
}

#[test]
fn claude_read_glob_grep_and_web_tools() {
    assert_eq!(
        target_of("Read", json!({ "file_path": "/a.ts" })).as_deref(),
        Some("/a.ts")
    );
    assert_eq!(
        facts("Grep", json!({ "pattern": "useQuery" })).kind,
        ToolKind::Search
    );
    assert_eq!(
        target_of("Glob", json!({ "pattern": "**/*.rs" })).as_deref(),
        Some("**/*.rs")
    );
    assert_eq!(
        facts("WebFetch", json!({ "url": "https://a.dev/x" })).kind,
        ToolKind::Web
    );
    assert_eq!(
        target_of("WebSearch", json!({ "query": "rust" })).as_deref(),
        Some("rust")
    );
}

#[test]
fn claude_edit_counts_lines_of_old_and_new() {
    let got = facts(
        "Edit",
        json!({ "file_path": "/a.ts", "old_string": "a\nb\nc", "new_string": "1\n2\n3\n4\n5" }),
    );

    assert_eq!((got.added, got.removed), (Some(5), Some(3)));
    assert_eq!(got.target.as_deref(), Some("/a.ts"));
}

#[test]
fn claude_multi_edit_sums_its_edits() {
    let got = facts(
        "MultiEdit",
        json!({ "file_path": "/a", "edits": [
            { "old_string": "a", "new_string": "b\nc" },
            { "old_string": "d\ne", "new_string": "f" },
        ] }),
    );

    assert_eq!((got.added, got.removed), (Some(3), Some(3)));
}

#[test]
fn claude_write_is_all_added_even_when_huge() {
    let content = "line\n".repeat(2000);
    let got = facts("Write", json!({ "file_path": "/w.ts", "content": content }));

    assert_eq!((got.added, got.removed), (Some(2000), None));
    assert_eq!(got.target.as_deref(), Some("/w.ts"));
}

#[test]
fn claude_agent_todo_plan_and_mcp() {
    assert_eq!(
        target_of("Task", json!({ "description": "review" })).as_deref(),
        Some("review")
    );
    assert_eq!(facts("Agent", json!({})).kind, ToolKind::Agent);
    assert_eq!(facts("TodoWrite", json!({})).kind, ToolKind::Todo);
    assert_eq!(facts("ExitPlanMode", json!({})).kind, ToolKind::Plan);

    let mcp = facts("mcp__github__create_issue", json!({}));

    assert_eq!(mcp.kind, ToolKind::Mcp);
    assert_eq!(mcp.target.as_deref(), Some("github.create_issue"));
}

#[test]
fn codex_items() {
    assert_eq!(
        target_of("commandExecution", json!({ "command": "ls -la" })).as_deref(),
        Some("ls -la")
    );
    assert_eq!(
        target_of(
            "fileChange",
            json!({ "changes": [{ "kind": "add", "path": "/w/a.rs" }] })
        )
        .as_deref(),
        Some("/w/a.rs")
    );
    assert_eq!(
        facts("webSearch", json!({ "query": "tokio" })).kind,
        ToolKind::Web
    );
    assert_eq!(facts("update_plan", json!({})).kind, ToolKind::Todo);
    assert_eq!(
        target_of(
            "mcpToolCall",
            json!({ "server": "docs", "tool": "find", "arguments": {} })
        )
        .as_deref(),
        Some("docs.find")
    );
}

#[test]
fn codex_apply_patch_counts_hunk_lines() {
    let patch = "*** Begin Patch\n*** Update File: src/a.rs\n@@\n-old\n+new\n+newer\n*** End Patch";
    let got = facts("apply_patch", json!({ "input": patch }));

    assert_eq!((got.added, got.removed), (Some(2), Some(1)));
    assert_eq!(got.target.as_deref(), Some("src/a.rs"));
    assert_eq!(
        tool_facts("apply_patch", patch).target.as_deref(),
        Some("src/a.rs")
    );
}

#[test]
fn patch_lines_that_look_like_headers_count_inside_a_hunk() {
    let patch = "@@ -1,2 +1,2 @@\n+++i\n---flag\n+x\n-y\n";
    let got = facts("apply_patch", json!({ "input": patch }));

    assert_eq!((got.added, got.removed), (Some(2), Some(2)));
}

#[test]
fn real_unified_headers_are_not_counted() {
    let patch = "--- a/x.rs\n+++ b/x.rs\n@@ -1 +1 @@\n-old\n+new\n";
    let got = facts("apply_patch", json!({ "input": patch }));

    assert_eq!((got.added, got.removed), (Some(1), Some(1)));
}

#[test]
fn invalid_json_keeps_the_kind_and_drops_the_target() {
    let got = tool_facts("Bash", "{\"command\": \"ls");

    assert_eq!(got.kind, ToolKind::Command);
    assert_eq!(got.target, None);
}

#[test]
fn unknown_names_are_other_with_no_target() {
    assert_eq!(
        facts("FancyTool", json!({ "path": "/a" })),
        ToolFacts::default()
    );
}

#[test]
fn old_json_decodes_to_the_default() {
    let back: ToolFacts = serde_json::from_str("{}").unwrap();

    assert!(back.is_default());
    assert_eq!(serde_json::to_string(&ToolKind::Mcp).unwrap(), "\"mcp\"");
}
