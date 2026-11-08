use serde_json::Value;

use crate::chat::chat_command_label::command_label;
use crate::chat::chat_tools::{Activity, activity_of, edit_paths};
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

/* masked before cutting: a cut secret stops matching */
fn clip(text: &str) -> String {
    let masked = without_secrets(text);
    let line = masked
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default();

    line.trim().chars().take(MAX_CHARS).collect()
}

fn key_text(key: &str, text: &str) -> String {
    match key {
        "command" => clip(&command_label(&without_secrets(text))),
        _ => clip(text),
    }
}

/* raw agent names like commandExecution read as Bash */
pub fn tool_display_name(name: &str) -> String {
    match activity_of(name) {
        Activity::Command => "Bash".to_owned(),
        _ => name.to_owned(),
    }
}

pub fn line_summary(input_preview: &str) -> String {
    if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(input_preview) {
        for key in KEYS {
            if let Some(Value::String(text)) = map.get(key) {
                return key_text(key, text);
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
    fn a_codex_command_shows_its_label_not_the_wrapper() {
        let input = r#"{"command":"/bin/bash -lc \"pnpm test\"","cwd":"/w"}"#;

        assert_eq!(line_summary(input), "pnpm test");
        assert_eq!(tool_display_name("commandExecution"), "Bash");
        assert_eq!(tool_display_name("Read"), "Read");
    }

    #[test]
    fn a_secret_across_the_cut_is_still_hidden() {
        let pad = "x".repeat(MAX_CHARS - 20);
        let secret = "ghp_abcdefghijklmnopqrstuvwxyz0123456789";
        let line = line_summary(&format!(r#"{{"command":"{pad} {secret}"}}"#));

        assert!(!line.contains("ghp_abcdefghijklmn"), "{line}");
    }

    #[test]
    fn secrets_never_reach_the_line() {
        let line = line_summary(
            r#"{"command":"curl -H 'Authorization: Bearer abcdefghijklmnop1234567890'"}"#,
        );

        assert!(!line.contains("abcdefghijklmnop1234567890"));
    }
}
