use super::*;

#[test]
fn tool_ids_cannot_accumulate_without_a_limit() {
    let mut state = UpdateState::default();

    for index in 0..4097 {
        map_update(
            &json!({
                "sessionUpdate": "tool_call", "toolCallId": format!("t-{index}"),
                "kind": "execute", "status": "completed",
            }),
            &mut state,
        );
    }

    assert!(
        state.tools.len() <= 4096,
        "finished tool IDs grew without bound"
    );
}

#[test]
fn pending_outputs_share_one_memory_budget() {
    let mut state = UpdateState::default();
    let output = "x".repeat(1024 * 1024);

    for index in 0..33 {
        map_update(
            &json!({
                "sessionUpdate": "tool_call", "toolCallId": format!("t-{index}"),
                "kind": "execute", "status": "in_progress",
                "content": [{ "type": "content", "content": { "type": "text", "text": output } }],
            }),
            &mut state,
        );
    }

    let held: usize = state.tools.values().map(|tool| tool.output.len()).sum();

    assert!(
        held <= 32 * 1024 * 1024,
        "pending outputs grew without bound"
    );
}
