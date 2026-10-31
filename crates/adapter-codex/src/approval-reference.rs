use serde_json::Value;

use crate::items::ToolItem;
use crate::reference::{ReferenceGuard, denial};
use crate::wire::text_at;

/* first write target inside a reference folder */
pub fn reference_denial(
    guard: &ReferenceGuard,
    tool: &ToolItem,
    started_changes: Option<&Value>,
) -> Option<String> {
    written_paths(tool, started_changes)
        .into_iter()
        .find_map(|path| guard.touched_root(&path).map(|root| denial(&path, root)))
}

fn written_paths(tool: &ToolItem, started_changes: Option<&Value>) -> Vec<String> {
    let mut paths = match tool.name.as_str() {
        "fileChange" => started_changes
            .or_else(|| tool.item.get("changes"))
            .map(change_paths)
            .unwrap_or_default(),
        "permissions" => permission_writes(&tool.item),
        _ => return Vec::new(),
    };

    paths.push(text_at(&tool.item, "/grantRoot").to_owned());
    paths.retain(|path| !path.is_empty());

    paths
}

fn change_paths(changes: &Value) -> Vec<String> {
    let Some(changes) = changes.as_array() else {
        return Vec::new();
    };

    changes
        .iter()
        .flat_map(|change| [text_at(change, "/path"), text_at(change, "/kind/move_path")])
        .map(str::to_owned)
        .collect()
}

fn permission_writes(item: &Value) -> Vec<String> {
    let entries = list_at(item, "/permissions/fileSystem/entries")
        .iter()
        .filter(|entry| text_at(entry, "/access") == "write")
        .map(|entry| text_at(entry, "/path/path"));

    let legacy = list_at(item, "/permissions/fileSystem/write")
        .iter()
        .filter_map(Value::as_str);

    entries.chain(legacy).map(str::to_owned).collect()
}

fn list_at<'a>(value: &'a Value, pointer: &str) -> &'a [Value] {
    value
        .pointer(pointer)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn tool(name: &str, item: Value) -> ToolItem {
        ToolItem {
            id: "i1".into(),
            name: name.into(),
            item,
        }
    }

    #[test]
    fn file_changes_report_paths_moves_and_grant_roots() {
        let changes = json!([
            { "path": "/w/a.rs", "kind": { "type": "add" } },
            { "path": "/w/b.rs", "kind": { "type": "update", "move_path": "/r/b.rs" } },
        ]);
        let request = tool("fileChange", json!({ "grantRoot": "/r" }));

        assert_eq!(
            written_paths(&request, Some(&changes)),
            ["/w/a.rs", "/w/b.rs", "/r/b.rs", "/r"]
        );
    }

    #[test]
    fn permission_requests_report_only_write_paths() {
        let request = tool(
            "permissions",
            json!({ "permissions": { "fileSystem": {
                "entries": [
                    { "access": "read", "path": { "type": "path", "path": "/r" } },
                    { "access": "write", "path": { "type": "path", "path": "/w" } },
                ],
                "write": ["/legacy"],
            } } }),
        );

        assert_eq!(written_paths(&request, None), ["/w", "/legacy"]);
    }

    #[test]
    fn commands_have_no_write_paths() {
        let request = tool("commandExecution", json!({ "command": "rm -rf /r" }));

        assert!(written_paths(&request, None).is_empty());
    }
}
