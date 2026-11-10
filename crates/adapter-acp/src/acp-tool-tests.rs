use serde_json::json;

use super::*;

#[test]
fn an_execute_call_uses_the_raw_command_not_the_markdown_title() {
    let update = json!({
        "kind": "execute",
        "title": "`ls -la`",
        "rawInput": { "command": "ls -la" },
    });

    assert_eq!(
        tool_name_and_input(&update),
        ("Bash".to_owned(), r#"{"command":"ls -la"}"#.to_owned())
    );
}

#[test]
fn a_placeholder_title_is_never_shown_as_the_command() {
    let update = json!({ "kind": "execute", "title": "Terminal" });

    assert_eq!(
        tool_name_and_input(&update),
        ("Bash".to_owned(), r#"{"command":""}"#.to_owned())
    );
}

#[test]
fn an_edit_without_raw_input_still_names_its_file_from_the_diff() {
    let update = json!({
        "kind": "edit",
        "content": [{ "type": "diff", "path": "/a/b.rs", "oldText": "x", "newText": "y" }],
    });

    assert_eq!(
        tool_name_and_input(&update),
        ("Edit".to_owned(), r#"{"file_path":"/a/b.rs"}"#.to_owned())
    );
}

#[test]
fn a_kindless_update_that_carries_a_diff_is_an_edit() {
    let update = json!({
        "content": [{ "type": "diff", "path": "/a/c.rs", "newText": "y" }],
    });

    assert_eq!(tool_name_and_input(&update).0, "Edit");
}

#[test]
fn an_unknown_kind_keeps_its_title_and_raw_input() {
    let update = json!({ "kind": "think", "title": "Planning", "rawInput": { "a": 1 } });

    assert_eq!(
        tool_name_and_input(&update),
        ("Planning".to_owned(), r#"{"a":1}"#.to_owned())
    );
}

#[test]
fn a_long_title_is_cut_with_an_ellipsis_the_server_can_see() {
    let update = json!({ "kind": "think", "title": "t".repeat(200) });
    let (name, _) = tool_name_and_input(&update);

    assert_eq!(name.chars().count(), 121);
    assert!(name.ends_with('…'));
}

#[test]
fn output_joins_text_parts_and_names_a_diff_but_skips_images() {
    let update = json!({
        "content": [
            { "type": "content", "content": { "type": "text", "text": "one" } },
            { "type": "content", "content": { "type": "image", "data": "AAAA" } },
            { "type": "diff", "path": "/a", "newText": "z" },
        ],
    });

    assert_eq!(tool_output(&update), "one\n[diff] /a\nz");
}

#[test]
fn a_huge_output_is_cut_on_a_char_boundary_and_marked() {
    let text = "é".repeat(OUTPUT_CAP);
    let cut = cap_text(&text, OUTPUT_CAP);

    assert!(cut.ends_with("[truncated]"));
    assert!(cut.len() < OUTPUT_CAP + 32);
    assert!(cut.starts_with('é'));
}
