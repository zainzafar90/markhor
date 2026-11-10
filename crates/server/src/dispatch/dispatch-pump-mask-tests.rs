use markhor_contract::adapter::AdapterEvent;
use markhor_contract::context_window::ContextFill;
use markhor_contract::ids::CommandId;
use markhor_contract::subagent_update::{SubagentStatus, SubagentUpdate};
use serde_json::json;

use super::AgentMask;
use crate::secrets::mask_fields::agent_secrets;

const SECRET: &str = "ghp_0123456789abcdef";

fn masked(events: Vec<AdapterEvent>) -> Vec<AdapterEvent> {
    let mut mask = AgentMask::new(agent_secrets(&[SECRET.to_owned()]));
    let mut out: Vec<AdapterEvent> = events.into_iter().flat_map(|e| mask.event(e)).collect();

    out.extend(mask.drain());
    out
}

fn text(events: &[AdapterEvent]) -> String {
    events
        .iter()
        .map(|event| match event {
            AdapterEvent::TextDelta(text) => format!("T:{text}|"),
            AdapterEvent::ReasoningDelta(text) => format!("R:{text}|"),
            other => format!("{other:?}|"),
        })
        .collect()
}

#[test]
fn a_secret_split_across_text_deltas_is_masked_in_order() {
    let out = masked(vec![
        AdapterEvent::ReasoningDelta("think ghp_01".into()),
        AdapterEvent::TextDelta("token ghp_0123".into()),
        AdapterEvent::TextDelta("456789abcdef ok".into()),
        AdapterEvent::ToolCall {
            tool_id: "t1".into(),
            name: "Bash".into(),
            input: format!("echo {SECRET}"),
        },
    ]);
    let shown = text(&out);

    assert!(!shown.contains("0123"), "{shown}");
    assert!(
        shown.starts_with("R:think |R:ghp_01|T:token |T:*** ok|"),
        "{shown}"
    );
    assert!(shown.contains("echo ***"), "{shown}");
}

#[test]
fn tool_output_results_and_errors_never_carry_the_secret() {
    let out = masked(vec![
        AdapterEvent::ToolOutput {
            tool_id: "t1".into(),
            delta: "TOKEN=ghp_01234".into(),
            replace: false,
        },
        AdapterEvent::ToolOutput {
            tool_id: "t1".into(),
            delta: "56789abcdef\n".into(),
            replace: false,
        },
        AdapterEvent::ToolResult {
            tool_id: "t1".into(),
            is_error: false,
            output: format!("TOKEN={SECRET}\n"),
        },
        AdapterEvent::Ended {
            status: markhor_contract::adapter::TurnEndStatus::Failed,
            error: Some(format!("bad {SECRET}")),
        },
    ]);
    let shown = text(&out);

    assert!(!shown.contains("01234"), "{shown}");
    assert_eq!(shown.matches("***").count(), 3, "{shown}");
}

#[test]
fn without_secrets_events_pass_unchanged() {
    let mut mask = AgentMask::new(agent_secrets(&[]));
    let event = AdapterEvent::TextDelta("ghp_".into());

    assert_eq!(mask.event(event.clone()), vec![event]);
    assert!(mask.drain().is_empty());
}

fn child(description: &str) -> SubagentUpdate {
    SubagentUpdate {
        tool_id: "t9".into(),
        task_id: "k9".into(),
        status: SubagentStatus::Running,
        description: description.into(),
        summary: None,
        last_tool: None,
        tool_uses: 0,
        total_tokens: 0,
    }
}

#[test]
fn metadata_between_text_deltas_keeps_the_held_prefix() {
    let out = masked(vec![
        AdapterEvent::TextDelta("token ghp_0123".into()),
        AdapterEvent::Subagent(child("working")),
        AdapterEvent::Context(ContextFill {
            used_tokens: 1,
            window_tokens: None,
        }),
        AdapterEvent::TextDelta("456789abcdef ok".into()),
    ]);
    let shown = text(&out);

    assert!(!shown.contains("456789"), "{shown}");
    assert!(shown.contains("T:*** ok|"), "{shown}");
}

const ODD: &str = "zq\"xv\\jk\nwy";

#[test]
fn a_secret_with_json_escapes_is_masked_in_inputs_summaries_and_origins() {
    let input = json!({ "command": format!("echo {ODD}"), ODD: 1 }).to_string();
    let mut mask = AgentMask::new(agent_secrets(&[ODD.to_owned()]));
    let mut out = mask.event(AdapterEvent::ToolCall {
        tool_id: "t1".into(),
        name: "Bash".into(),
        input: input.clone(),
    });

    out.extend(mask.event(AdapterEvent::ApprovalRequested {
        native_id: "n1".into(),
        tool_name: "Bash".into(),
        summary: input[..input.len() - 3].to_owned(),
        can_allow_session: false,
        origin: Some(format!("child {ODD}")),
    }));
    out.extend(mask.event(AdapterEvent::SteerRefused {
        command_id: CommandId::new_v7(),
        reason: format!("busy {ODD}"),
    }));
    let shown = text(&out);

    for part in ["zq", "xv", "jk", "wy"] {
        assert!(!shown.contains(part), "{shown}");
    }

    let AdapterEvent::ToolCall { input, .. } = &out[0] else {
        panic!("{shown}");
    };
    let value: serde_json::Value = serde_json::from_str(input).unwrap();

    assert_eq!(value, json!({ "command": "echo ***", "***": 1 }));
}

#[test]
fn an_approval_summary_cut_inside_a_secret_shows_none_of_it() {
    let out = masked(vec![AdapterEvent::ApprovalRequested {
        native_id: "n1".into(),
        tool_name: "Edit".into(),
        summary: "/a.rs\nlet key = \"ghp_01234…".into(),
        can_allow_session: false,
        origin: None,
    }]);
    let shown = text(&out);

    assert!(!shown.contains("ghp_0"), "{shown}");
    assert!(shown.contains("let key = \\\"***…"), "{shown}");
}
