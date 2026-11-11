use super::*;
use crate::tool_facts::{ToolFacts, tool_facts};
use serde_json::json;

fn facts(name: &str, input: Value) -> ToolFacts {
    tool_facts(name, &input.to_string())
}

#[test]
fn bash_description_is_one_limited_line() {
    let long = format!("Run lint\n{}", "x".repeat(300));
    let got = facts(
        "Bash",
        json!({ "command": "pnpm lint", "description": long }),
    );

    assert_eq!(got.description.as_deref(), Some("Run lint"));
    assert_eq!(got.target.as_deref(), Some("pnpm lint"));
    assert_eq!(
        facts("Bash", json!({ "command": "ls", "description": " " })).description,
        None
    );
    assert_eq!(
        facts("Read", json!({ "file_path": "/a", "description": "x" })).description,
        None
    );
}

#[test]
fn only_a_true_run_in_background_marks_a_command() {
    let on = json!({ "command": "sleep 9", "run_in_background": true });
    let off = json!({ "command": "sleep 9", "run_in_background": false });

    assert!(facts("Bash", on).background);
    assert!(!facts("Bash", off).background);
    assert!(!facts("Bash", json!({ "command": "ls" })).background);
    assert!(!facts("Read", json!({ "run_in_background": true })).background);
}

#[test]
fn stop_calls_name_their_task() {
    let stop = facts("TaskStop", json!({ "task_id": "bg1" }));

    assert_eq!(stop.stops.as_deref(), Some("bg1"));
    assert_eq!(
        facts("KillShell", json!({ "shell_id": "bg2" }))
            .stops
            .as_deref(),
        Some("bg2")
    );
    assert_eq!(facts("Bash", json!({ "task_id": "bg1" })).stops, None);
    assert_eq!(facts("TaskStop", json!({})).stops, None);
}

#[test]
fn new_facts_round_trip_and_stay_off_the_wire_when_empty() {
    let got = facts(
        "Bash",
        json!({ "command": "x", "description": "Run x", "run_in_background": true }),
    );
    let back: ToolFacts = serde_json::from_str(&serde_json::to_string(&got).unwrap()).unwrap();

    assert_eq!(back, got);

    let plain = serde_json::to_string(&facts("Bash", json!({ "command": "x" }))).unwrap();

    assert!(!plain.contains("description") && !plain.contains("background"));
}
