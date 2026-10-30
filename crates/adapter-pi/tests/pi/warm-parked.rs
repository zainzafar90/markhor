use std::time::{Duration, Instant};

use markhor_contract::adapter::{Adapter, AdapterEvent};

use crate::fake_pi::{FakePi, ended, fake, fast_timeouts};
use crate::warm::{COMPLETED, chat_request, follow_up, parked_then_completed, serve, spawns, turn};

async fn until(check: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);

    while Instant::now() < deadline {
        if check() {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    false
}

fn parked_with(frames: &str) -> FakePi {
    let fake = fake("turn", "text-turn.jsonl");

    serve(&fake, "FAKE_PI_NEXT_FRAMES", "second-turn.jsonl");
    serve(&fake, "FAKE_PI_PARKED_FRAMES", frames);

    fake
}

fn shows_text(events: &[AdapterEvent], text: &str) -> bool {
    events.contains(&AdapterEvent::TextDelta(text.to_owned()))
}

#[tokio::test]
async fn a_parked_pi_drains_its_own_run_and_cancels_its_dialog_so_the_next_turn_sees_neither() {
    let fake = parked_with("parked-wake.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let first = chat_request(&fake, true);
    let (_, one) = turn(&adapter, first.clone()).await;

    assert!(parked_then_completed(&one), "{one:?}");
    assert!(
        until(|| {
            let sent = fake.logged("stdin");

            sent.contains("\"wake-ask\"") && sent.contains("\"cancelled\":true")
        })
        .await,
        "a dialog asked while parked was never cancelled"
    );

    let (_, two) = turn(&adapter, follow_up(&first)).await;

    assert!(parked_then_completed(&two), "{two:?}");
    assert!(!shows_text(&two, "Wake"), "{two:?}");
    assert!(shows_text(&two, "Again"), "{two:?}");
    assert_eq!(spawns(&fake), 1);
}

#[tokio::test]
async fn a_run_still_open_when_the_chat_returns_holds_the_prompt_until_it_settles() {
    let fake = parked_with("parked-open.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let first = chat_request(&fake, true);
    let (_, one) = turn(&adapter, first.clone()).await;
    let chat = first.conversation_id;

    assert!(parked_then_completed(&one), "{one:?}");
    assert!(
        until(|| adapter
            .warm_activity(chat)
            .is_some_and(|activity| activity.busy))
        .await,
        "a run started while parked never showed as busy"
    );

    let (_, two) = turn(&adapter, follow_up(&first)).await;

    assert!(parked_then_completed(&two), "{two:?}");
    assert!(
        !shows_text(&two, "Wake") && !shows_text(&two, "Late"),
        "{two:?}"
    );
    assert!(shows_text(&two, "Again"), "{two:?}");
}

#[tokio::test]
async fn a_pi_whose_extension_switched_sessions_is_not_parked_for_the_old_one() {
    let fake = fake("turn", "switched-turn.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let (_, events) = turn(&adapter, chat_request(&fake, true)).await;

    assert_eq!(*ended(&events), COMPLETED);
    assert!(!events.contains(&AdapterEvent::Parked), "{events:?}");
    assert!(adapter.warm_chats().is_empty());
}
