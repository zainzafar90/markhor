use serde_json::json;

use super::*;

#[test]
fn tool_names_drop_the_suffix_and_map_shell() {
    assert_eq!(tool_name(&json!({ "readToolCall": {} })), "read");
    assert_eq!(tool_name(&json!({ "shellToolCall": {} })), "bash");
    assert_eq!(tool_name(&json!({ "semSearchToolCall": {} })), "search");
    assert_eq!(tool_name(&json!({ "a": {}, "b": {} })), "tool");
}

#[test]
fn input_is_the_args_and_a_shell_result_joins_its_streams() {
    let started = json!({ "shellToolCall": { "args": { "command": "ls" } } });
    let done = json!({ "shellToolCall": { "args": {}, "result": {
        "success": { "exitCode": 0, "stdout": "a.txt", "stderr": "warn" }
    } } });

    assert_eq!(tool_input(&started), r#"{"command":"ls"}"#);
    assert_eq!(tool_outcome(&done), (false, "a.txt\nwarn".to_owned()));
}

#[test]
fn any_result_kind_but_success_is_an_error() {
    let rejected = json!({ "editToolCall": { "result": { "rejected": { "reason": "no" } } } });
    let timeout = json!({ "shellToolCall": { "result": { "timeout": {} } } });
    let pending = json!({ "readToolCall": { "args": {} } });

    assert_eq!(
        tool_outcome(&rejected),
        (true, r#"{"reason":"no"}"#.to_owned())
    );
    assert_eq!(tool_outcome(&timeout), (true, "{}".to_owned()));
    assert_eq!(tool_outcome(&pending), (false, String::new()));
}

#[test]
fn long_output_is_cut_on_a_character_boundary() {
    let long = "é".repeat(MAX_TEXT);
    let done = json!({ "readToolCall": { "result": { "success": { "content": long } } } });
    let (_, output) = tool_outcome(&done);

    assert!(output.ends_with(CUT_MARK));
    assert!(output.len() <= MAX_TEXT + CUT_MARK.len());
}

#[test]
fn sibling_keys_beside_the_call_do_not_hide_the_tool() {
    let real = json!({
        "hookAdditionalContexts": [],
        "createPlanToolCall": { "args": { "plan": "# P" } },
        "toolCallId": "c1",
        "startedAtMs": "1"
    });

    assert_eq!(tool_name(&real), "createPlan");
    assert_eq!(plan_text(&real).as_deref(), Some("# P"));
}
