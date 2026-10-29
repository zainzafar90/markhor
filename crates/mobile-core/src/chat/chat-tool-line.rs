use serde_json::Value;

use crate::chat::chat_tools::edit_paths;
use crate::wire::wire_redact::without_secrets;

const KEYS: [&str; 8] = [
    "command",
    "file_path",
    "filePath",
    "path",
    "pattern",
    "url",
    "query",
    "description",
];
const MAX_CHARS: usize = 120;

fn clip(text: &str) -> String {
    let line = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();

    without_secrets(&line.trim().chars().take(MAX_CHARS).collect::<String>())
}

/* the one thing a tool call is about, for its single line */
pub fn line_summary(input_preview: &str) -> String {
    if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(input_preview) {
        for key in KEYS {
            if let Some(Value::String(text)) = map.get(key) {
                return clip(text);
            }
        }
    }

    match edit_paths(input_preview).first() {
        Some(path) => clip(path),
        None => clip(input_preview),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_command_or_path_is_the_line() {
        assert_eq!(line_summary(r#"{"command":"ls -la\nmore"}"#), "ls -la");
        assert_eq!(line_summary(r#"{"file_path":"/w/a.rs","x":1}"#), "/w/a.rs");
        assert_eq!(line_summary("plain text\nsecond"), "plain text");
        assert_eq!(line_summary(""), "");
    }

    #[test]
    fn secrets_never_reach_the_line() {
        let line = line_summary(
            r#"{"command":"curl -H 'Authorization: Bearer abcdefghijklmnop1234567890'"}"#,
        );

        assert!(!line.contains("abcdefghijklmnop1234567890"));
    }
}
