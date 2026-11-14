use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::subagent_facts::SubagentFacts;
use crate::tool_facts_lines::edit_counts;
use crate::tool_facts_paths::edit_paths;
use crate::tool_facts_steps::{background, description, stops};

const TARGET_LIMIT: usize = 200;
const PATHS_LIMIT: usize = 50;
pub(crate) const PATH_KEYS: [&str; 4] = ["file_path", "filePath", "path", "notebook_path"];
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub paths: Vec<String>,
    /* only when the agent reported it */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    /* only an Agent call that ran a sub-agent */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subagent: Option<Box<SubagentFacts>>,
    /* a command's own plain-words summary */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /* a command started with run_in_background */
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub background: bool,
    /* the background task id a stop call names */
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stops: Option<String>,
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

    let mut paths = match kind {
        ToolKind::Edit => edit_paths(input, value),
        _ => Vec::new(),
    };
    let target = match paths.first() {
        Some(first) => Some(first.clone()),
        None => target(kind, name, value),
    };

    /* one path is the target already */
    paths.truncate(PATHS_LIMIT);

    ToolFacts {
        kind,
        target: target.map(first_line_limited),
        added,
        removed,
        paths: if paths.len() > 1 { paths } else { Vec::new() },
        exit_code: None,
        subagent: None,
        description: description(kind, value),
        background: background(kind, value),
        stops: stops(name, value),
    }
}

fn target(kind: ToolKind, name: &str, value: Option<&Value>) -> Option<String> {
    match kind {
        ToolKind::Command => command_text(value?),
        ToolKind::Read => text_of(value?, &PATH_KEYS),
        ToolKind::Search => text_of(value?, &PATTERN_KEYS),
        ToolKind::Web => text_of(value?, &["url"]).or_else(|| text_of(value?, &PATTERN_KEYS)),
        ToolKind::Mcp => mcp_target(name, value),
        ToolKind::Agent => text_of(value?, &["description"]),
        ToolKind::Edit | ToolKind::Todo | ToolKind::Plan | ToolKind::Other => None,
    }
}

pub(crate) fn text_of(value: &Value, keys: &[&str]) -> Option<String> {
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

pub(crate) fn first_line_limited(text: String) -> String {
    let line = text.lines().next().unwrap_or("").trim();

    line.chars().take(TARGET_LIMIT).collect()
}

#[cfg(test)]
#[path = "tool-facts-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "tool-facts-harness-tests.rs"]
mod harness_tests;
