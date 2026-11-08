use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};

use crate::fake_opencode::{collect, ended, fake, fast_timeouts, text_of};

#[tokio::test]
async fn an_end_frame_with_nulls_and_a_lone_surrogate_still_ends_the_turn() {
    let fake = fake("garbled-end-turn");

    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());
    let events = collect(&mut handle).await;

    assert_eq!(text_of(&events), "Hi \u{fffd}");
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
