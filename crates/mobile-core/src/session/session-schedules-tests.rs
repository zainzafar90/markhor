use markhor_contract::schedule_task::ScheduleTaskList;

use crate::session::session_ids::schedule_task_id;
use crate::session::session_schedules::schedule_rows;

const ID: &str = "0193a000-0000-7000-8000-000000000001";

fn list(last_run: &str) -> ScheduleTaskList {
    let json = format!(
        r#"{{"environment_id":"{ID}","tasks":[{{"task_id":"{ID}","name":"Nightly","prompt":"go",
        "schedule":{{"kind":"at_time","time":"09:00","weekdays":[]}},"time_zone":"UTC",
        "target":{{"kind":"new_chat","project_id":"{ID}","mode":"in_folder"}},"enabled":true,"created_by":"person",
        "version":1,"next_due_at":"2026-11-11T09:00:00Z","paused_reason":null,
        "catch_up_minutes":0,"limit_guard_percent":0,"created_at":"2026-11-10T09:00:00Z",
        "last_run":{last_run}}}]}}"#
    );

    serde_json::from_str(&json).expect("list decodes")
}

fn run(state: &str, reason: &str) -> String {
    format!(
        r#"{{"run_id":"{ID}","task_id":"{ID}","due_at":"2026-11-10T09:00:00Z","state":"{state}","reason":{reason},"conversation_id":null,"command_id":null,"ended_at":null}}"#
    )
}

#[test]
fn row_carries_name_next_run_and_switch() {
    let rows = schedule_rows(list("null"));

    assert_eq!(rows[0].name, "Nightly");
    assert!(rows[0].enabled);
    assert_eq!(rows[0].next_due_at.as_deref(), Some("2026-11-11T09:00:00Z"));
    assert_eq!(rows[0].last_result, None);
}

#[test]
fn last_result_names_state_and_reason() {
    let failed = schedule_rows(list(&run("failed", r#""agent offline""#)));
    let done = schedule_rows(list(&run("done", "null")));

    assert_eq!(
        failed[0].last_result.as_deref(),
        Some("failed: agent offline")
    );
    assert_eq!(done[0].last_result.as_deref(), Some("done"));
}

#[test]
fn row_carries_version_for_the_switch() {
    assert_eq!(schedule_rows(list("null"))[0].version, 1);
}

#[test]
fn switch_body_matches_the_server_route() {
    let body = markhor_contract::schedule_task::SetScheduleEnabled {
        expected_version: 3,
        enabled: false,
    };

    assert_eq!(
        serde_json::to_string(&body).expect("encodes"),
        r#"{"expected_version":3,"enabled":false}"#
    );
}

#[test]
fn bad_task_id_is_refused_before_any_call() {
    assert!(schedule_task_id("nope").is_err());
    assert!(schedule_task_id(ID).is_ok());
}
