use std::time::Duration;

use markhor_adapter_pi::Timeouts;
use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision, SteerInput};
use markhor_contract::agent_input_select::SelectOrder;
use markhor_contract::ids::CommandId;

use crate::fake_pi::{collect, fake, fast_timeouts, wait_for};

fn steer_first() -> Timeouts {
    Timeouts {
        select: SelectOrder::SteerFirst,
        ..fast_timeouts()
    }
}

#[tokio::test]
async fn a_declined_dialog_reaches_pi_before_the_steer_that_declined_it() {
    let fake = fake("turn", "dialog-turn.jsonl");
    let (_adapter, mut handle) = fake.start(steer_first(), fake.request(false, None));

    wait_for(&mut handle, |event| {
        matches!(event, AdapterEvent::ApprovalRequested { .. })
    })
    .await;

    let deny = ApprovalDecision {
        native_id: "c1".into(),
        answer: ApprovalAnswer::Deny,
    };
    let steer = SteerInput {
        command_id: CommandId::new_v7(),
        text: "do something else".to_owned(),
    };

    handle.decisions.try_send(deny).unwrap();
    handle.steers.try_send(steer).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    handle.request_interrupt();
    collect(&mut handle).await;

    let sent = fake.sent();
    let declined_at = sent.iter().position(|line| line["id"] == "c1");
    let steered_at = sent.iter().position(|line| line["type"] == "steer");

    assert!(
        declined_at.is_some() && steered_at > declined_at,
        "{sent:?}"
    );
}
