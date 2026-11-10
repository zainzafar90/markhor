use serde_json::Value;

use crate::items::ToolItem;
use crate::wire::text_at;

pub const SUMMARY_LIMIT: usize = 4096;

/* fileChange requests omit changes; item/started has them */
pub fn summary(tool: &ToolItem, started_changes: Option<&Value>) -> String {
    let mut lines = match tool.name.as_str() {
        "fileChange" => started_changes
            .or_else(|| tool.item.get("changes"))
            .map(change_lines)
            .unwrap_or_default(),
        "permissions" => permission_lines(&tool.item),
        "mcpServerElicitation" => elicitation_lines(&tool.item),
        _ => command_lines(&tool.item),
    };

    let root = text_at(&tool.item, "/grantRoot");
    let reason = text_at(&tool.item, "/reason");

    if !root.is_empty() {
        lines.push(format!("Write access under {root}"));
    }

    if !reason.is_empty() {
        lines.push(format!("Reason: {reason}"));
    }

    if lines.is_empty() {
        lines.push("File changes".to_owned());
    }

    clip(lines.join("\n"), SUMMARY_LIMIT)
}

fn permission_lines(item: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    let permissions = item.get("permissions").cloned().unwrap_or_default();

    if permissions.pointer("/network/enabled") == Some(&Value::Bool(true)) {
        lines.push("Network access".to_owned());
    }

    for entry in list_at(&permissions, "/fileSystem/entries") {
        let path = entry
            .pointer("/path/path")
            .or_else(|| entry.pointer("/path/pattern"));
        let shown = path.map_or_else(|| entry["path"].to_string(), text);

        lines.push(format!("{} {shown}", text_at(entry, "/access")));
    }

    for (access, key) in [("read", "/fileSystem/read"), ("write", "/fileSystem/write")] {
        for path in list_at(&permissions, key) {
            lines.push(format!("{access} {}", text(path)));
        }
    }

    lines
}

fn list_at<'a>(value: &'a Value, pointer: &str) -> &'a [Value] {
    value
        .pointer(pointer)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn text(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

fn elicitation_lines(item: &Value) -> Vec<String> {
    vec![
        text_at(item, "/message").to_owned(),
        format!("from {}", text_at(item, "/serverName")),
    ]
}

fn command_lines(item: &Value) -> Vec<String> {
    let mut lines = vec![text_at(item, "/command").to_owned()];
    let cwd = text_at(item, "/cwd");

    if !cwd.is_empty() {
        lines.push(format!("in {cwd}"));
    }

    lines
}

fn change_lines(changes: &Value) -> Vec<String> {
    let Some(changes) = changes.as_array() else {
        return Vec::new();
    };

    changes.iter().map(change_line).collect()
}

/* kind is a string or {type, move_path} */
fn change_line(change: &Value) -> String {
    let path = text_at(change, "/path");
    let moved = text_at(change, "/kind/move_path");
    let kind = match change.get("kind") {
        Some(Value::String(kind)) => kind.as_str(),
        Some(kind) => text_at(kind, "/type"),
        None => "",
    };

    let kind = if kind.is_empty() { "change" } else { kind };

    if moved.is_empty() {
        return format!("{kind} {path}");
    }

    format!("{kind} {path} -> {moved}")
}

fn clip(mut text: String, limit: usize) -> String {
    if text.len() <= limit {
        return text;
    }

    let mut end = limit - '…'.len_utf8();

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    text.truncate(end);
    /* the server masks a secret cut here */
    text.push('…');

    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::tool_item;
    use serde_json::json;

    fn tool(item: Value) -> ToolItem {
        tool_item(&item).unwrap()
    }

    #[test]
    fn commands_show_their_cwd_and_reason() {
        let command = tool(json!({
            "type": "commandExecution", "id": "c1", "command": "touch x", "cwd": "/w",
            "reason": "needs network",
        }));

        assert_eq!(
            summary(&command, None),
            "touch x\nin /w\nReason: needs network"
        );
    }

    #[test]
    fn file_changes_list_paths_and_kinds_from_the_started_item() {
        let request = tool(json!({ "type": "fileChange", "id": "f1" }));
        let changes = json!([
            { "path": "/w/a.rs", "kind": { "type": "add" }, "diff": "+a" },
            { "path": "/w/b.rs", "kind": { "type": "update", "move_path": "/w/c.rs" } },
            { "path": "/w/d.rs", "kind": "delete" },
        ]);

        assert_eq!(
            summary(&request, Some(&changes)),
            "add /w/a.rs\nupdate /w/b.rs -> /w/c.rs\ndelete /w/d.rs"
        );
        assert_eq!(summary(&request, None), "File changes");
    }

    #[test]
    fn summaries_stop_at_4_kib_on_a_char_boundary() {
        let long = "é".repeat(SUMMARY_LIMIT);
        let command = tool(json!({ "type": "commandExecution", "id": "c1", "command": long }));

        let text = summary(&command, None);

        assert!(text.len() <= SUMMARY_LIMIT);
        assert!(text.len() > SUMMARY_LIMIT - 2);
        assert!(text.ends_with('…'));
    }
}
