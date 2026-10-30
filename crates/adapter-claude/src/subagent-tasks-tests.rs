use markhor_contract::adapter::AdapterEvent;
use markhor_contract::ids::NativeSessionId;

use crate::normalize::Normalizer;
use crate::wire::parse_frame;

fn feed(normalizer: &mut Normalizer, line: &str) -> Vec<AdapterEvent> {
    let frame = parse_frame(line).unwrap_or_else(|error| panic!("{error}: {line}"));

    normalizer.frame(frame, false).events
}

fn normalizer() -> Normalizer {
    Normalizer::new(&NativeSessionId(
        "0190f0a0-0000-7000-8000-000000000001".into(),
    ))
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
