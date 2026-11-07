use crate::tool_facts::{ToolFacts, tool_facts};
use serde_json::Value;
use serde_json::json;

fn facts(name: &str, input: Value) -> ToolFacts {
    tool_facts(name, &input.to_string())
}

#[test]
fn two_file_unified_diff_without_diff_lines_ignores_second_headers() {
    let patch = "--- a/x.rs\n+++ b/x.rs\n@@ -1 +1,2 @@\n-old\n+new\n+more\n--- a/y.rs\n+++ b/y.rs\n@@ -1 +1 @@\n-a\n+b\n";
    let got = facts("apply_patch", json!({ "input": patch }));

    assert_eq!((got.added, got.removed), (Some(3), Some(2)));
}

#[test]
fn codex_context_lines_keep_the_hunk_open() {
    let patch = "*** Update File: a\n@@\n ctx\n-x\n ctx\n+y\n*** End Patch";
    let got = facts("apply_patch", json!({ "input": patch }));

    assert_eq!((got.added, got.removed), (Some(1), Some(1)));
}

#[test]
fn multi_file_patch_lists_every_path() {
    let patch = "*** Begin Patch\n*** Update File: a.rs\n@@\n-x\n+y\n*** Add File: b.rs\n+z\n*** Delete File: c.rs\n*** End Patch";
    let got = facts("apply_patch", json!({ "input": patch }));

    assert_eq!(got.target.as_deref(), Some("a.rs"));
    assert_eq!(got.paths, ["a.rs", "b.rs", "c.rs"]);
    assert_eq!(tool_facts("apply_patch", patch).paths.len(), 3);
}

#[test]
fn file_change_item_lists_every_path_and_one_path_stays_empty() {
    let got = facts(
        "fileChange",
        json!({ "changes": [{ "path": "/a" }, { "path": "/b" }] }),
    );
    let single = facts("Edit", json!({ "file_path": "/a", "new_string": "x" }));

    assert_eq!(got.paths, ["/a", "/b"]);
    assert!(single.paths.is_empty());
}

#[test]
fn paths_are_capped_at_fifty() {
    let patch: String = (0..80).map(|n| format!("*** Add File: f{n}\n")).collect();

    assert_eq!(tool_facts("apply_patch", &patch).paths.len(), 50);
}
