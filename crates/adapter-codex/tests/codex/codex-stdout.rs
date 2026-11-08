use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};

use crate::fake_codex::{collect, ended, fake, fast_timeouts};

#[tokio::test]
async fn a_non_utf8_byte_in_one_line_does_not_end_the_turn() {
    let fake = fake("turn", "bad-byte-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;

    assert!(events.contains(&AdapterEvent::TextDelta("Hello".into())));
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
