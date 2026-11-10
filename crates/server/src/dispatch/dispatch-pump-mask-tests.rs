use markhor_contract::adapter::AdapterEvent;

use super::AgentMask;

const SECRET: &str = "ghp_0123456789abcdef";

fn masked(events: Vec<AdapterEvent>) -> Vec<AdapterEvent> {
    let mut mask = AgentMask::new(&[SECRET.to_owned()]);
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
    let mut mask = AgentMask::new(&[]);
    let event = AdapterEvent::TextDelta("ghp_".into());

    assert_eq!(mask.event(event.clone()), vec![event]);
    assert!(mask.drain().is_empty());
}
