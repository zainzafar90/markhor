use serde_json::json;

use super::{ShellChunk, shell_chunk};

/* shape from opencode 2.2.1 GET /api/shell/:id/output */
#[test]
fn the_real_reply_reads_as_text_and_cursor() {
    let reply = json!({
        "location": { "directory": "/work" },
        "data": { "output": "line1\nline2\nline3\n", "cursor": 18, "size": 18, "truncated": false },
    });

    assert_eq!(
        shell_chunk(&reply),
        Ok(ShellChunk {
            text: "line1\nline2\nline3\n".into(),
            cursor: 18,
            size: 18,
        })
    );
}

#[test]
fn a_reply_without_a_cursor_is_an_error() {
    assert!(shell_chunk(&json!({ "data": { "output": "x" } })).is_err());
    assert!(shell_chunk(&json!({})).is_err());
}
