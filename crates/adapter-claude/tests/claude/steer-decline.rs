use std::time::Duration;

use markhor_adapter_claude::Timeouts;
use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision};
use markhor_contract::agent_input_select::SelectOrder;
use markhor_contract::ids::CommandId;
use markhor_contract::turn_input::SteerInput;
use serde_json::Value;

use crate::fake_claude::{fake, fast_timeouts};
use crate::steer::{stdin_lines, wait_for, wait_for_stdin};

fn steer_first() -> Timeouts {
    Timeouts {
        select: SelectOrder::SteerFirst,
        ..fast_timeouts()
    }
}

#[tokio::test]
async fn a_declined_approval_reaches_claude_before_the_steer_that_declined_it() {
    let fake = fake("approve-wait", "approval-bash.jsonl");
    let (_adapter, mut handle) = fake.start(steer_first(), fake.request(false, None));

    wait_for(&mut handle, |event| {
        matches!(event, AdapterEvent::ApprovalRequested { .. })
    })
    .await;

    let deny = ApprovalDecision {
        native_id: "req-1".into(),
        answer: ApprovalAnswer::Deny,
    };
    let steer = SteerInput {
        command_id: CommandId::new_v7(),
        text: "do something else".to_owned(),
    };

    handle.decisions.try_send(deny).unwrap();
    handle.steers.try_send(steer).unwrap();
    wait_for_stdin(&fake, 3).await;
    tokio::time::sleep(Duration::from_millis(50)).await;

    let lines = stdin_lines(&fake);
    let behavior = &lines[1]["response"]["response"]["behavior"];

    assert_eq!(behavior, &Value::from("deny"), "{lines:?}");
    assert_eq!(lines[2]["type"], Value::from("user"), "{lines:?}");
}
