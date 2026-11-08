#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::Path;

use markhor_contract::adapter::AdapterEvent;
use markhor_contract::ids::NativeSessionId;
use serde_json::{Value, json};

use crate::normalize::Normalizer;
use crate::task_store::TaskStore;
use crate::wire::parse_frame;

const SESSION: &str = "0190f0a0-0000-7000-8000-000000000001";

fn write_task(root: &Path, list: &str, file: &str, body: &str) {
    let dir = root.join("tasks").join(list);

    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(file), body).unwrap();
}

fn task(id: &str, subject: &str, status: &str) -> String {
    json!({ "id": id, "subject": subject, "status": status }).to_string()
}

fn list_output(normalizer: &mut Normalizer, text: &str) -> String {
    let call = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"tl","name":"TaskList","input":{}}]}}"#;
    let result = json!({"type":"user","message":{"content":[
        {"type":"tool_result","tool_use_id":"tl","content":text}]}});

    normalizer.frame(parse_frame(call).unwrap(), false);

    let events = normalizer
        .frame(parse_frame(&result.to_string()).unwrap(), false)
        .events;

    match events.as_slice() {
        [AdapterEvent::ToolResult { output, .. }] => output.clone(),
        other => panic!("unexpected events {other:?}"),
    }
}

fn normalizer(root: &Path) -> Normalizer {
    Normalizer::new(&NativeSessionId(SESSION.into()))
        .with_task_store(TaskStore::new(root, None, SESSION))
}

fn ids(output: &str) -> Vec<String> {
    let value: Value = serde_json::from_str(output).unwrap();

    value["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|task| task["id"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn an_unreadable_task_list_result_is_read_from_the_task_files_in_order() {
    let dir = tempfile::tempdir().unwrap();

    write_task(
        dir.path(),
        SESSION,
        "10.json",
        &task("10", "Last", "pending"),
    );
    write_task(
        dir.path(),
        SESSION,
        "2.json",
        &task("2", "Second", "in_progress"),
    );
    write_task(
        dir.path(),
        SESSION,
        "1.json",
        &task("1", "First", "completed"),
    );
    write_task(
        dir.path(),
        SESSION,
        "3.json",
        r#"{"id":"3","subject":"Hidden","status":"pending","metadata":{"_internal":true}}"#,
    );
    write_task(dir.path(), SESSION, "4.json", "not json");
    write_task(
        dir.path(),
        SESSION,
        "notes.json",
        &task("5", "Stray", "pending"),
    );

    let output = list_output(&mut normalizer(dir.path()), "tasks are stored elsewhere");

    assert_eq!(ids(&output), ["1", "2", "10"]);
    assert!(output.contains(r#""status":"in_progress""#));
}

#[test]
fn a_readable_task_list_result_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();

    write_task(dir.path(), SESSION, "1.json", &task("1", "Disk", "pending"));

    let mut normalizer = normalizer(dir.path());

    for text in ["#9 [pending] Live", "No tasks found", r#"{"tasks":[]}"#] {
        assert_eq!(list_output(&mut normalizer, text), text);
    }
}

#[test]
fn a_missing_store_leaves_the_result_as_the_agent_sent_it() {
    let dir = tempfile::tempdir().unwrap();

    assert_eq!(list_output(&mut normalizer(dir.path()), "odd"), "odd");
}

#[test]
fn the_list_id_env_names_the_folder_and_is_sanitised() {
    let dir = tempfile::tempdir().unwrap();

    write_task(
        dir.path(),
        "team-a-b",
        "1.json",
        &task("1", "Shared", "pending"),
    );

    let store = TaskStore::new(dir.path(), Some(" team/a.b "), SESSION);

    assert_eq!(ids(&store.list_json().unwrap()), ["1"]);
}
