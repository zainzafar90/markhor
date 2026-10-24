use std::time::Duration;

use serde_json::{Value, json};
use zenro_adapter_claude::Timeouts;
use zenro_contract::adapter::{AdapterEvent, ApprovalDecision, TurnEndStatus, TurnHandle};

use crate::fake_claude::{FakeClaude, collect, ended, fake, fast_timeouts, next_event};

const INPUT: &str = r#"{"command":"touch zenro-approval-test","description":"Create a file"}"#;

async fn wait_for_approval(handle: &mut TurnHandle) -> AdapterEvent {
    loop {
        match next_event(handle).await {
            Some(event @ AdapterEvent::ApprovalRequested { .. }) => return event,
            Some(_) => continue,
            None => panic!("turn ended before ApprovalRequested"),
        }
    }
}

async fn decide(handle: &TurnHandle, allow: bool) {
    let decision = ApprovalDecision {
        native_id: "req-1".into(),
        allow,
    };

    handle.decisions.send(decision).await.unwrap();
}

fn controls(fake: &FakeClaude) -> Vec<Value> {
    fake.logged("stdin")
        .lines()
        .skip(1)
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn response(request_id: &str, body: Value) -> Value {
    json!({
        "type": "control_response",
        "response": { "subtype": "success", "request_id": request_id, "response": body },
    })
}

fn deny(request_id: &str, message: &str) -> Value {
    response(
        request_id,
        json!({ "behavior": "deny", "message": message }),
    )
}

fn tool_result(is_error: bool, output: &str) -> AdapterEvent {
    AdapterEvent::ToolResult {
        tool_id: "toolu_01".into(),
        is_error,
        output: output.into(),
    }
}

fn completed() -> AdapterEvent {
    AdapterEvent::Ended {
        status: TurnEndStatus::Completed,
        error: None,
    }
}

#[tokio::test]
async fn a_tool_request_becomes_an_approval_with_a_summary() {
    let fake = fake("approve", "approval-bash.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    assert_eq!(
        wait_for_approval(&mut handle).await,
        AdapterEvent::ApprovalRequested {
            native_id: "req-1".into(),
            tool_name: "Bash".into(),
            summary: "touch zenro-approval-test".into(),
        }
    );
}

#[tokio::test]
async fn allow_echoes_the_original_input_and_the_tool_runs() {
    let fake = fake("approve", "approval-bash.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_approval(&mut handle).await;
    decide(&handle, true).await;

    let events = collect(&mut handle).await;
    let input: Value = serde_json::from_str(INPUT).unwrap();

    assert!(events.contains(&tool_result(false, "ran")), "{events:?}");
    assert_eq!(*ended(&events), completed());
    assert_eq!(
        controls(&fake),
        [response(
            "req-1",
            json!({ "behavior": "allow", "updatedInput": input })
        )]
    );
}

#[tokio::test]
async fn deny_tells_claude_it_was_denied_in_zenro() {
    let fake = fake("approve", "approval-bash.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_approval(&mut handle).await;
    decide(&handle, false).await;

    let events = collect(&mut handle).await;

    assert!(events.contains(&tool_result(true, "denied")), "{events:?}");
    assert_eq!(*ended(&events), completed());
    assert_eq!(controls(&fake), [deny("req-1", "Denied in Zenro")]);
}

#[tokio::test]
async fn questions_are_denied_at_once_without_an_approval() {
    let fake = fake("approve", "approval-question.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    let events = collect(&mut handle).await;

    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::ApprovalRequested { .. })),
        "{events:?}"
    );
    assert_eq!(*ended(&events), completed());
    assert_eq!(
        controls(&fake),
        [deny("req-q", "Zenro can't answer questions yet")]
    );
}

#[tokio::test]
async fn the_silence_watchdog_waits_while_an_approval_is_pending() {
    let fake = fake("approve", "approval-bash.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_millis(200),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for_approval(&mut handle).await;
    tokio::time::sleep(timeouts.silence * 5).await;
    decide(&handle, true).await;

    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), completed());
}

#[tokio::test]
async fn interrupt_while_pending_denies_then_interrupts() {
    let fake = fake("approve-wait", "approval-bash.jsonl");
    let request = fake.request(false, None);
    let interrupt_id = format!("zenro-interrupt-{}", request.run_id);

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    wait_for_approval(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;

    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
    assert_eq!(
        controls(&fake),
        [
            deny("req-1", "Denied in Zenro"),
            json!({
                "type": "control_request",
                "request_id": interrupt_id,
                "request": { "subtype": "interrupt" },
            }),
        ]
    );
}
