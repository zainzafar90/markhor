use markhor_contract::adapter::AdapterEvent;
use markhor_contract::ids::NativeSessionId;
use markhor_contract::subagent_update::{SubagentStatus, SubagentUpdate};

use crate::normalize::Normalizer;
use crate::wire::parse_frame;

fn feed(normalizer: &mut Normalizer, line: &str) -> Vec<AdapterEvent> {
    let line = line.replace("{{session}}", SESSION);
    let frame = parse_frame(&line).unwrap_or_else(|error| panic!("{error}: {line}"));

    normalizer.frame(frame, false).events
}

const SESSION: &str = "0190f0a0-0000-7000-8000-000000000001";

fn normalizer() -> Normalizer {
    Normalizer::new(&NativeSessionId(SESSION.into()))
}

#[test]
fn a_subagent_task_update_reaches_the_shared_list() {
    let mut normalizer = normalizer();
    let call = feed(
        &mut normalizer,
        r#"{"type":"assistant","parent_tool_use_id":"t1","message":{"content":[{"type":"tool_use","id":"tu1","name":"TaskUpdate","input":{"taskId":"1","status":"completed"}}]}}"#,
    );
    let result = feed(
        &mut normalizer,
        r#"{"type":"user","parent_tool_use_id":"t1","message":{"content":[{"type":"tool_result","tool_use_id":"tu1","content":"Updated task #1 status"}]}}"#,
    );

    assert_eq!(
        call,
        [AdapterEvent::ToolCall {
            tool_id: "tu1".into(),
            name: "TaskUpdate".into(),
            input: r#"{"status":"completed","taskId":"1"}"#.into(),
        }]
    );
    assert_eq!(
        result,
        [AdapterEvent::ToolResult {
            tool_id: "tu1".into(),
            is_error: false,
            output: "Updated task #1 status".into(),
        }]
    );
}

#[test]
fn a_subagent_todo_write_never_replaces_the_parent_list() {
    let mut normalizer = normalizer();
    let call = feed(
        &mut normalizer,
        r#"{"type":"assistant","parent_tool_use_id":"t1","message":{"content":[{"type":"tool_use","id":"tw","name":"TodoWrite","input":{"todos":[]}}]}}"#,
    );
    let result = feed(
        &mut normalizer,
        r#"{"type":"user","parent_tool_use_id":"t1","message":{"content":[{"type":"tool_result","tool_use_id":"tw","content":"ok"}]}}"#,
    );

    assert!(call.is_empty());
    assert!(result.is_empty());
}

fn recorded_updates() -> Vec<SubagentUpdate> {
    let mut normalizer = normalizer();

    include_str!("../tests/fixtures/t3/nested-subagents.jsonl")
        .lines()
        .flat_map(|line| feed(&mut normalizer, line))
        .filter_map(|event| match event {
            AdapterEvent::Subagent(update) => Some(update),
            _ => None,
        })
        .collect()
}

#[test]
fn a_recorded_nested_subagent_run_reports_each_agent_task_once_it_ends() {
    let updates = recorded_updates();
    let states: Vec<(&str, SubagentStatus)> = updates
        .iter()
        .map(|update| (update.task_id.as_str(), update.status))
        .collect();

    assert_eq!(
        states,
        [
            ("a5d7d869cbb05c754", SubagentStatus::Running),
            ("a5d7d869cbb05c754", SubagentStatus::Running),
            ("a412f30077dfd84dd", SubagentStatus::Running),
            ("a5d7d869cbb05c754", SubagentStatus::Running),
            ("a412f30077dfd84dd", SubagentStatus::Completed),
            ("a5d7d869cbb05c754", SubagentStatus::Completed),
        ]
    );
}

#[test]
fn progress_carries_the_last_tool_and_the_end_its_summary() {
    let updates = recorded_updates();

    assert_eq!(updates[1].last_tool.as_deref(), Some("Agent"));
    assert_eq!((updates[1].tool_uses, updates[1].total_tokens), (1, 22278));
    assert_eq!(updates[1].tool_id, "toolu_018KtoDGi7PryvcFdRWgFPzm");
    assert_eq!(updates[5].summary.as_deref(), Some("CHILD_DONE"));
}

#[test]
fn a_late_progress_frame_does_not_reopen_an_ended_agent() {
    let mut normalizer = normalizer();
    let frames = [
        r#"{"type":"system","subtype":"task_started","task_id":"a1","tool_use_id":"t1","task_type":"local_agent"}"#,
        r#"{"type":"system","subtype":"task_notification","task_id":"a1","tool_use_id":"t1","status":"stopped"}"#,
        r#"{"type":"system","subtype":"task_progress","task_id":"a1","tool_use_id":"t1"}"#,
    ];
    let updates: Vec<_> = frames
        .iter()
        .flat_map(|line| feed(&mut normalizer, line))
        .collect();

    assert_eq!(updates.len(), 2);
    assert!(matches!(
        &updates[1],
        AdapterEvent::Subagent(update) if update.status == SubagentStatus::Stopped
    ));
}

fn request(tool_use_id: &str, agent_id: &str) -> crate::control::ControlRequestBody {
    crate::control::ControlRequestBody {
        tool_use_id: tool_use_id.into(),
        agent_id: agent_id.into(),
        ..Default::default()
    }
}

#[test]
fn an_approval_from_a_child_tool_names_its_subagent() {
    let mut normalizer = normalizer();

    feed(
        &mut normalizer,
        r#"{"type":"system","subtype":"task_started","task_id":"a1","tool_use_id":"t1","task_type":"local_agent","description":"Find the flaky test"}"#,
    );
    feed(
        &mut normalizer,
        r#"{"type":"assistant","parent_tool_use_id":"t1","message":{"content":[{"type":"tool_use","id":"child1","name":"Bash","input":{}}]}}"#,
    );

    let by_tool = normalizer.approval_origin(&request("child1", ""));
    let by_agent = normalizer.approval_origin(&request("other", "a1"));

    assert_eq!(by_tool.as_deref(), Some("Find the flaky test"));
    assert_eq!(by_agent.as_deref(), Some("Find the flaky test"));
}

#[test]
fn an_approval_from_the_main_agent_has_no_origin() {
    let mut normalizer = normalizer();

    feed(
        &mut normalizer,
        r#"{"type":"system","subtype":"task_started","task_id":"a1","tool_use_id":"t1","task_type":"local_agent","description":"Find the flaky test"}"#,
    );

    assert_eq!(normalizer.approval_origin(&request("main1", "")), None);
}

#[test]
fn a_held_approval_keeps_its_subagent_into_the_next_turn() {
    let mut first = normalizer();

    feed(
        &mut first,
        r#"{"type":"system","subtype":"task_started","task_id":"a1","tool_use_id":"t1","task_type":"local_agent","description":"Find the flaky test"}"#,
    );
    feed(
        &mut first,
        r#"{"type":"assistant","parent_tool_use_id":"t1","message":{"content":[{"type":"tool_use","id":"child1","name":"Bash","input":{}}]}}"#,
    );

    let mut next = normalizer();

    assert_eq!(next.approval_origin(&request("child1", "")), None);
    next.adopt_subagents(first.take_subagents());

    assert_eq!(
        next.approval_origin(&request("child1", "")).as_deref(),
        Some("Find the flaky test")
    );
}

#[test]
fn a_long_label_is_cut_with_an_ellipsis_the_server_can_see() {
    use crate::subagent_tasks::clipped_label;

    assert_eq!(clipped_label("short"), "short");
    assert!(clipped_label(&"l".repeat(200)).ends_with('…'));
}
