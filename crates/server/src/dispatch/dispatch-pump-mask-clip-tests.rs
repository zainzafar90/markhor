use markhor_contract::adapter::AdapterEvent;
use markhor_contract::adapter::TurnEndStatus;

use super::AgentMask;
use crate::secrets::mask_fields::agent_secrets;

const SECRET: &str = "ghp_0123456789abcdef";

fn shown(event: AdapterEvent) -> String {
    let mut mask = AgentMask::new(agent_secrets(&[SECRET.to_owned()]));

    format!("{:?}", mask.event(event))
}

#[test]
fn a_tool_input_cut_by_acp_hides_the_secret_start() {
    let shown = shown(AdapterEvent::ToolCall {
        tool_id: "t".into(),
        name: "Bash".into(),
        input: "{\"command\":\"echo ghp_0123\n… [truncated]".into(),
    });

    assert!(!shown.contains("ghp_0"), "{shown}");
    assert!(shown.contains("***"), "{shown}");
}

#[test]
fn a_tool_name_cut_with_an_ellipsis_hides_the_secret_start() {
    let shown = shown(AdapterEvent::ToolCall {
        tool_id: "t".into(),
        name: "run ghp_01…".into(),
        input: String::new(),
    });

    assert!(!shown.contains("ghp_0"), "{shown}");
}

#[test]
fn a_tool_output_cut_by_cursor_hides_the_secret_start() {
    let shown = shown(AdapterEvent::ToolResult {
        tool_id: "t".into(),
        output: "ok ghp_0123\n[output cut]".into(),
        is_error: false,
    });

    assert!(!shown.contains("ghp_0"), "{shown}");
}

#[test]
fn a_cut_end_error_hides_the_secret_start() {
    let shown = shown(AdapterEvent::Ended {
        status: TurnEndStatus::Failed,
        error: Some("failed: ghp_01234…".into()),
    });

    assert!(!shown.contains("ghp_0"), "{shown}");
}

#[test]
fn text_without_a_cut_mark_keeps_a_secret_like_tail() {
    let shown = shown(AdapterEvent::Ended {
        status: TurnEndStatus::Failed,
        error: Some("failed: ghp_01234".into()),
    });

    assert!(shown.contains("ghp_01234"), "{shown}");
}

#[test]
fn clipped_json_with_overlapping_secrets_hides_the_longer_tail() {
    let secrets = ["abcdef".to_owned(), "abcdefghi".to_owned()];
    let mut mask = AgentMask::new(agent_secrets(&secrets));
    let shown = format!(
        "{:?}",
        mask.event(AdapterEvent::ToolCall {
            tool_id: "t".into(),
            name: "Bash".into(),
            input: "{\"command\":\"echo abcdefg\n[output cut]".into(),
        })
    );

    assert!(shown.contains(r#"echo ***\n[output cut]"#), "{shown}");
}

#[test]
fn a_clip_mark_split_across_deltas_hides_the_secret_start() {
    let mut mask = AgentMask::new(agent_secrets(&["s3cret".to_owned()]));
    let mut out = mask.event(AdapterEvent::TextDelta("run s3c\n".into()));

    out.extend(mask.event(AdapterEvent::TextDelta("[output cut]".into())));
    out.extend(mask.drain());

    let shown = format!("{out:?}");

    assert!(!shown.contains("s3c"), "{shown}");
    assert!(shown.contains("***"), "{shown}");
}

const TWICE: &str = "{\"command\":\"run a\\\\\\\"bc\n[output cut]";
const LEAK: &str = "a\\\\\\\"bc";

fn raw(events: &[AdapterEvent]) -> String {
    events
        .iter()
        .map(|event| match event {
            AdapterEvent::ToolResult { output, .. } => output.as_str(),
            AdapterEvent::TextDelta(text) => text.as_str(),
            _ => "",
        })
        .collect()
}

#[test]
fn a_twice_escaped_secret_prefix_in_a_result_is_hidden() {
    let mut mask = AgentMask::new(agent_secrets(&["a\"bcdef".to_owned()]));
    let out = mask.event(AdapterEvent::ToolResult {
        tool_id: "t".into(),
        output: TWICE.into(),
        is_error: false,
    });
    let shown = raw(&out);

    assert!(shown.contains("***"), "{shown}");
    assert!(!shown.contains(LEAK), "{shown}");
}

#[test]
fn a_twice_escaped_secret_prefix_in_a_stream_is_hidden() {
    let mut mask = AgentMask::new(agent_secrets(&["a\"bcdef".to_owned()]));
    let mut out = mask.event(AdapterEvent::TextDelta(TWICE.into()));

    out.extend(mask.drain());

    let shown = raw(&out);

    assert!(shown.contains("***"), "{shown}");
    assert!(!shown.contains(LEAK), "{shown}");
}
