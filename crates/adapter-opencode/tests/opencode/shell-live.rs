use std::time::{Duration, Instant};

use markhor_contract::adapter::AdapterEvent;
use serde_json::json;

use crate::fake_opencode::{collect, ended, fake_with, fast_timeouts, wait_for_text};

const TOOL: &str = "msg_a_ses_fake1:call_1";
const SLOW: u64 = 3;

/* fake replies match opencode 2.2.1 */
fn shell(extra: serde_json::Value) -> serde_json::Value {
    let mut shell = json!({ "id": "sh_fake1", "lines": ["1", "2", "3"], "step": 0.3 });

    shell
        .as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());

    json!({ "shell": shell })
}

#[tokio::test]
async fn a_running_shell_streams_output_before_its_result() {
    let fake = fake_with("shell-tool-turn", shell(json!({})));

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    let events = collect(&mut handle).await;
    let result = events
        .iter()
        .position(|event| matches!(event, AdapterEvent::ToolResult { .. }))
        .unwrap();
    let streamed: String = events[..result]
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::ToolOutput {
                tool_id,
                delta,
                replace: false,
            } if tool_id == TOOL => Some(delta.as_str()),
            _ => None,
        })
        .collect();

    assert_eq!(streamed, "1\n2\n3\n");
    assert!(
        !events[result..]
            .iter()
            .any(|event| matches!(event, AdapterEvent::ToolOutput { .. }))
    );
    assert!(matches!(ended(&events), AdapterEvent::Ended { .. }));
}

#[tokio::test]
async fn a_slow_shell_output_does_not_delay_text_or_interrupt() {
    let fake = fake_with("shell-interrupt-turn", shell(json!({ "delay": SLOW })));
    let started = Instant::now();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_text(&mut handle).await;
    assert!(started.elapsed() < Duration::from_secs(SLOW));

    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert!(started.elapsed() < Duration::from_secs(SLOW));
    assert!(matches!(ended(&events), AdapterEvent::Ended { .. }));
}

#[tokio::test]
async fn a_slow_poll_still_streams_all_output_before_the_result() {
    let fake = fake_with("shell-tool-turn", shell(json!({ "delay": 0.8 })));

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    let events = collect(&mut handle).await;
    let result = events
        .iter()
        .position(|event| matches!(event, AdapterEvent::ToolResult { .. }))
        .unwrap();
    let streamed: String = events[..result]
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::ToolOutput { delta, .. } => Some(delta.as_str()),
            _ => None,
        })
        .collect();

    assert_eq!(streamed, "1\n2\n3\n");
}
