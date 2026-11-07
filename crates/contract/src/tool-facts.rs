use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::tool_facts_lines::edit_counts;

const TARGET_LIMIT: usize = 200;
const PATH_KEYS: [&str; 4] = ["file_path", "filePath", "path", "notebook_path"];
const PATTERN_KEYS: [&str; 3] = ["pattern", "query", "globPattern"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolKind {
    Read,
    Edit,
    Command,
    Search,
    Web,
    Mcp,
    Agent,
    Todo,
    Plan,
    #[default]
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ToolFacts {
    #[serde(default)]
    pub kind: ToolKind,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub added: Option<u32>,
    #[serde(default)]
    pub removed: Option<u32>,
}

impl ToolFacts {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

pub fn tool_kind(name: &str) -> ToolKind {
    let lower = name.to_ascii_lowercase();

    if lower.starts_with("mcp__") {
        return ToolKind::Mcp;
    }

    match lower.as_str() {
        "bash" | "shell" | "commandexecution" | "exec_command" | "local_shell" | "execute" => {
            ToolKind::Command
        }
        "edit" | "multiedit" | "notebookedit" | "write" | "patch" | "apply_patch"
        | "filechange" | "delete" => ToolKind::Edit,
        "read" | "view" | "ls" | "list" | "notebookread" => ToolKind::Read,
        "grep" | "glob" | "find" | "search" | "codesearch" => ToolKind::Search,
        "websearch" | "webfetch" => ToolKind::Web,
        "mcptoolcall" | "mcp" => ToolKind::Mcp,
        "task" | "agent" => ToolKind::Agent,
        "todowrite" | "todoread" | "update_plan" | "taskcreate" | "taskupdate" | "tasklist"
        | "taskget" => ToolKind::Todo,
        "exitplanmode" | "enterplanmode" | "createplan" => ToolKind::Plan,
        _ => ToolKind::Other,
    }
}

/* reads the whole input once, before any cut */
pub fn tool_facts(name: &str, input: &str) -> ToolFacts {
    let kind = tool_kind(name);
    let parsed = serde_json::from_str::<Value>(input).ok();
    let value = parsed.as_ref();
    let (added, removed) = match kind {
        ToolKind::Edit => edit_counts(input, value),
        _ => (None, None),
    };

    ToolFacts {
        kind,
        target: target(kind, name, input, value).map(first_line_limited),
        added,
        removed,
    }
}

fn target(kind: ToolKind, name: &str, input: &str, value: Option<&Value>) -> Option<String> {
    match kind {
        ToolKind::Command => command_text(value?),
        ToolKind::Read => text_of(value?, &PATH_KEYS),
        ToolKind::Edit => edit_path(input, value),
        ToolKind::Search => text_of(value?, &PATTERN_KEYS),
        ToolKind::Web => text_of(value?, &["url"]).or_else(|| text_of(value?, &PATTERN_KEYS)),
        ToolKind::Mcp => mcp_target(name, value),
        ToolKind::Agent => text_of(value?, &["description"]),
        ToolKind::Todo | ToolKind::Plan | ToolKind::Other => None,
    }
}

fn text_of(value: &Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .filter_map(|key| value.get(*key)?.as_str())
        .map(str::trim)
        .find(|text| !text.is_empty())
        .map(str::to_owned)
}

fn command_text(value: &Value) -> Option<String> {
    let command = value.get("command")?;

    match command.as_array() {
        Some(parts) => {
            let words: Vec<&str> = parts.iter().filter_map(Value::as_str).collect();

            (!words.is_empty()).then(|| words.join(" "))
        }
        None => text_of(value, &["command"]),
    }
}

fn edit_path(input: &str, value: Option<&Value>) -> Option<String> {
    let Some(value) = value else {
        return patch_path(input);
    };

    text_of(value, &PATH_KEYS)
        .or_else(|| {
            value
                .pointer("/changes/0/path")?
                .as_str()
                .map(str::to_owned)
        })
        .or_else(|| patch_path(&text_of(value, &["input", "patch"])?))
}

/* first file header of an apply_patch body */
fn patch_path(patch: &str) -> Option<String> {
    patch.lines().find_map(|line| {
        ["*** Add File: ", "*** Update File: ", "*** Delete File: "]
            .iter()
            .find_map(|head| line.strip_prefix(head))
            .map(|path| path.trim().to_owned())
    })
}

fn mcp_target(name: &str, value: Option<&Value>) -> Option<String> {
    if let Some(rest) = name.strip_prefix("mcp__") {
        let (server, tool) = rest.split_once("__")?;

        return Some(format!("{server}.{tool}"));
    }

    let value = value?;
    let tool = text_of(value, &["tool", "toolName"])?;

    match text_of(value, &["server", "providerIdentifier"]) {
        Some(server) => Some(format!("{server}.{tool}")),
        None => Some(tool),
    }
}

fn first_line_limited(text: String) -> String {
    let line = text.lines().next().unwrap_or("").trim();

    line.chars().take(TARGET_LIMIT).collect()
}

#[cfg(test)]
#[path = "tool-facts-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tool-facts-harness-tests.rs"]
mod harness_tests;
