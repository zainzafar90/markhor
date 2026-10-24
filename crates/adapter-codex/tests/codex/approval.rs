use std::time::Duration;

use serde_json::json;
use zenro_adapter_codex::Timeouts;
use zenro_contract::adapter::{AdapterEvent, ApprovalDecision, TurnEndStatus, TurnHandle};

use crate::fake_codex::{collect, ended, fake, fast_timeouts, next_event};

const COMPLETED: AdapterEvent = AdapterEvent::Ended {
    status: TurnEndStatus::Completed,
    error: None,
};

async fn wait_for_approval(handle: &mut TurnHandle) -> AdapterEvent {
    loop {
        match next_event(handle).await {
            Some(event @ AdapterEvent::ApprovalRequested { .. }) => return event,
            Some(_) => continue,
            None => panic!("turn ended before any approval"),
        }
    }
}

async fn decide(handle: &TurnHandle, native_id: &str, allow: bool) {
    let decision = ApprovalDecision {
        native_id: native_id.into(),
        allow,
    };

    handle.decisions.send(decision).await.unwrap();
}

fn call(input: &str) -> AdapterEvent {
    AdapterEvent::ToolCall {
        tool_id: "call-1".into(),
        name: "commandExecution".into(),
        input: input.into(),
    }
}

fn result(is_error: bool, output: &str) -> AdapterEvent {
    AdapterEvent::ToolResult {
        tool_id: "call-1".into(),
        is_error,
        output: output.into(),
    }
}

#[tokio::test]
async fn allow_accepts_and_the_command_runs() {
    let fake = fake("turn", "approval-accept.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    assert_eq!(
        wait_for_approval(&mut handle).await,
        AdapterEvent::ApprovalRequested {
            native_id: "100".into(),
            tool_name: "commandExecution".into(),
            summary: "touch zenro-approval-test\nin /w".into(),
        }
    );

    decide(&handle, "999", false).await;
    decide(&handle, "100", true).await;

    let events = collect(&mut handle).await;

    assert_eq!(
        fake.sent()[4],
        json!({ "id": 100, "result": { "decision": "accept" } })
    );
    assert_eq!(
        events,
        [
            call(r#"{"command":"touch zenro-approval-test","cwd":"/w"}"#),
            result(false, ""),
            COMPLETED,
        ]
    );
}

#[tokio::test]
async fn deny_declines_and_reports_one_failed_result() {
    let fake = fake("turn", "approval.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_approval(&mut handle).await;
    decide(&handle, "100", false).await;

    let events = collect(&mut handle).await;

    assert_eq!(
        fake.sent()[4],
        json!({ "id": 100, "result": { "decision": "decline" } })
    );
    assert_eq!(
        events,
        [
            call(r#"{"command":"rm -rf /tmp/zenro-x","cwd":"/w"}"#),
            result(true, "Denied in Zenro."),
            COMPLETED,
        ]
    );
}

#[tokio::test]
async fn the_watchdog_waits_while_an_approval_is_pending() {
    let fake = fake("turn", "approval-accept.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_millis(800),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));

    wait_for_approval(&mut handle).await;
    tokio::time::sleep(Duration::from_millis(2000)).await;
    decide(&handle, "100", true).await;

    let events = collect(&mut handle).await;

    assert_eq!(*ended(&events), COMPLETED);
}

#[tokio::test]
async fn interrupt_declines_pending_approvals_then_interrupts() {
    let fake = fake("turn", "approval-interrupt.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for_approval(&mut handle).await;
    handle.request_interrupt();

    let events = collect(&mut handle).await;
    let sent = fake.sent();

    assert_eq!(
        sent[4],
        json!({ "id": 100, "result": { "decision": "decline" } })
    );
    assert_eq!(sent[5]["method"], "turn/interrupt");
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Interrupted,
            error: None,
        }
    );
}

#[tokio::test]
async fn file_change_approvals_summarise_paths_and_kinds() {
    let fake = fake("turn", "file-approval.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    assert_eq!(
        wait_for_approval(&mut handle).await,
        AdapterEvent::ApprovalRequested {
            native_id: "101".into(),
            tool_name: "fileChange".into(),
            summary: "add /w/a.rs\nupdate /w/b.rs".into(),
        }
    );

    decide(&handle, "101", true).await;

    assert_eq!(*ended(&collect(&mut handle).await), COMPLETED);
}

#[tokio::test]
async fn questions_are_declined_as_a_failed_tool_result() {
    let fake = fake("turn", "question.jsonl");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    let reply = &fake.sent()[4];

    assert_eq!(reply["id"], 102);
    assert_eq!(
        reply["error"]["message"],
        "Zenro can't answer questions yet"
    );
    assert!(matches!(
        &events[1],
        AdapterEvent::ToolCall { tool_id, name, .. } if tool_id == "ask-1" && name == "requestUserInput"
    ));
    assert_eq!(
        events[2],
        AdapterEvent::ToolResult {
            tool_id: "ask-1".into(),
            is_error: true,
            output: "Zenro can't answer questions yet".into(),
        }
    );
    assert_eq!(*ended(&events), COMPLETED);
}
