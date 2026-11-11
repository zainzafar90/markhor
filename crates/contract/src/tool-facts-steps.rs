use serde_json::Value;

use crate::tool_facts::{ToolKind, first_line_limited, text_of};

pub fn description(kind: ToolKind, value: Option<&Value>) -> Option<String> {
    match kind {
        ToolKind::Command => text_of(value?, &["description"]).map(first_line_limited),
        _ => None,
    }
}

pub fn background(kind: ToolKind, value: Option<&Value>) -> bool {
    kind == ToolKind::Command
        && value
            .and_then(|input| input.get("run_in_background"))
            .and_then(Value::as_bool)
            == Some(true)
}

pub fn stops(name: &str, value: Option<&Value>) -> Option<String> {
    match name.to_ascii_lowercase().as_str() {
        "taskstop" | "killshell" | "killbash" => {
            text_of(value?, &["task_id", "shell_id", "bash_id"]).map(first_line_limited)
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "tool-facts-steps-tests.rs"]
mod tests;
