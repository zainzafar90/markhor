use markhor_contract::adapter::AdapterEvent;
use markhor_contract::agent_input_limits::MAX_QUEUED_BYTES;

use crate::fake_claude::{fast_timeouts, next_event};
use crate::steer::{steer, steer_fake, wait_for};

#[tokio::test]
async fn a_steer_too_big_for_stdin_is_refused_with_its_reason() {
    let fake = steer_fake("steer-turn.jsonl", "take", 1);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    wait_for(&mut handle, |event| {
        matches!(event, AdapterEvent::TextDelta(_))
    })
    .await;

    let huge = "x".repeat(MAX_QUEUED_BYTES + 1);
    let command_id = steer(&handle, &huge).await;

    loop {
        match next_event(&mut handle).await {
            Some(AdapterEvent::SteerRefused {
                command_id: refused,
                reason,
            }) => {
                assert_eq!(refused, command_id);
                assert!(reason.contains("too much"), "{reason}");

                return;
            }
            Some(AdapterEvent::SteerDelivered { .. }) => panic!("a refused steer was delivered"),
            Some(_) => continue,
            None => panic!("the refusal never reached the sender"),
        }
    }
}
