/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/testkit/fixtures/pi_compaction/pi_transcript.ndjson (test shape) */
use markhor_contract::wire_repair::parse_lenient;
use serde_json::Value;

use crate::wire::text_at;
use markhor_contract::unix_time::unix_millis;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub at: Option<i64>,
    pub kind: EntryKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    User {
        text: String,
    },
    Assistant {
        text: String,
        tool_calls: Vec<String>,
        stop_reason: String,
    },
    ToolResult {
        call_id: String,
    },
    Compaction,
    Other,
}

/* None means the line is unparseable */
pub fn parse_entry(line: &str) -> Option<Entry> {
    let entry = parse_lenient(line).ok()?;
    let message = &entry["message"];

    let at = message["timestamp"]
        .as_i64()
        .or_else(|| unix_millis(text_at(&entry, "/timestamp")));

    let kind = match (text_at(&entry, "/type"), text_at(message, "/role")) {
        ("message", "user") => EntryKind::User {
            text: texts(&message["content"]),
        },
        ("message", "assistant") => EntryKind::Assistant {
            text: texts(&message["content"]),
            tool_calls: tool_calls(&message["content"]),
            stop_reason: text_at(message, "/stopReason").to_owned(),
        },
        ("message", "toolResult") => EntryKind::ToolResult {
            call_id: text_at(message, "/toolCallId").to_owned(),
        },
        ("compaction", _) => EntryKind::Compaction,
        _ => EntryKind::Other,
    };

    Some(Entry { at, kind })
}

fn texts(content: &Value) -> String {
    if let Some(text) = content.as_str() {
        return text.to_owned();
    }

    blocks(content, "text")
        .filter_map(|block| block.get("text").and_then(Value::as_str))
        .collect()
}

fn tool_calls(content: &Value) -> Vec<String> {
    blocks(content, "toolCall")
        .filter_map(|block| block.get("id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect()
}

fn blocks<'a>(content: &'a Value, kind: &'a str) -> impl Iterator<Item = &'a Value> {
    content
        .as_array()
        .into_iter()
        .flatten()
        .filter(move |block| text_at(block, "/type") == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_parse_by_role() {
        let user = r#"{"type":"message","id":"a","message":{"role":"user","content":[{"type":"text","text":"Hi"}],"timestamp":5}}"#;
        let reply = r#"{"type":"message","timestamp":"1970-01-01T00:00:01Z","message":{"role":"assistant","content":[{"type":"text","text":"Yo"},{"type":"toolCall","id":"c1","name":"bash"}],"stopReason":"toolUse"}}"#;
        let result = r#"{"type":"message","message":{"role":"toolResult","toolCallId":"c1"}}"#;

        assert_eq!(
            parse_entry(user),
            Some(Entry {
                at: Some(5),
                kind: EntryKind::User { text: "Hi".into() }
            })
        );

        assert_eq!(
            parse_entry(reply).map(|entry| (entry.at, entry.kind)),
            Some((
                Some(1000),
                EntryKind::Assistant {
                    text: "Yo".into(),
                    tool_calls: vec!["c1".into()],
                    stop_reason: "toolUse".into(),
                }
            ))
        );

        assert!(matches!(
            parse_entry(result).map(|entry| entry.kind),
            Some(EntryKind::ToolResult { call_id }) if call_id == "c1"
        ));

        assert_eq!(
            parse_entry(r#"{"type":"session","id":"s"}"#).map(|e| e.kind),
            Some(EntryKind::Other)
        );

        assert_eq!(parse_entry("{"), None);
    }

    #[test]
    fn a_recorded_compaction_entry_is_a_compaction() {
        let entry = r#"{"type":"compaction","id":"f5058450","parentId":"705e1e5c","timestamp":"2026-01-01T00:00:34.035Z","summary":"Goal","firstKeptEntryId":"70c802be","tokensBefore":1901,"fromHook":false}"#;

        assert_eq!(
            parse_entry(entry).map(|entry| entry.kind),
            Some(EntryKind::Compaction)
        );
    }
}
