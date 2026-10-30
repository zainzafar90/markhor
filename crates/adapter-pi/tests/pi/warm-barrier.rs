use markhor_contract::adapter::AdapterEvent;

use crate::fake_pi::{fake, fast_timeouts};
use crate::warm::{chat_request, follow_up, parked_then_completed, serve, turn};

async fn resume_with_barrier(start: &str, busy: &str, settled: &str) -> Vec<AdapterEvent> {
    let fake = fake("turn", "text-turn.jsonl");
    let frames = fake.root.path().join("barrier.jsonl");
    let replay = format!(
        "{start}\n{{\"type\":\"message_update\",\"assistantMessageEvent\":{{\"type\":\"text_delta\",\"contentIndex\":0,\"delta\":\"Wake\"}}}}\n{{\"type\":\"agent_settled\",\"aborted\":false}}\n{settled}\n"
    );

    std::fs::write(&frames, replay).unwrap();
    serve(&fake, "FAKE_PI_NEXT_FRAMES", "second-turn.jsonl");

    let env = fake.cwd.join("fake-pi.env");
    let mut contents = std::fs::read_to_string(&env).unwrap();

    contents.push_str(&format!(
        "FAKE_PI_PARKED_FRAMES='{}'\nFAKE_PI_BUSY_STATE='{busy}'\n",
        frames.display()
    ));
    std::fs::write(env, contents).unwrap();

    let adapter = fake.adapter(fast_timeouts());
    let first = chat_request(&fake, true);
    let (_, one) = turn(&adapter, first.clone()).await;

    assert!(parked_then_completed(&one), "{one:?}");

    let (_, two) = turn(&adapter, follow_up(&first)).await;

    assert!(
        !two.contains(&AdapterEvent::TextDelta("Wake".to_owned())),
        "foreign output escaped the barrier: {two:?}"
    );

    two
}

#[tokio::test]
async fn a_start_queued_at_resume_is_foreign_until_a_fresh_idle_state() {
    let events = resume_with_barrier("START_STATE", "\"isStreaming\":true", "STATE").await;

    assert!(parked_then_completed(&events), "{events:?}");
    assert!(events.contains(&AdapterEvent::TextDelta("Again".to_owned())));
}

#[tokio::test]
async fn native_streaming_blocks_the_prompt_even_without_a_start_frame() {
    let events = resume_with_barrier("BUSY_STATE", "\"isStreaming\":true", "STATE").await;

    assert!(parked_then_completed(&events), "{events:?}");
}

#[tokio::test]
async fn native_compaction_blocks_the_prompt_even_without_a_start_frame() {
    let events = resume_with_barrier("BUSY_STATE", "\"isCompacting\":true", "STATE").await;

    assert!(parked_then_completed(&events), "{events:?}");
}

#[tokio::test]
async fn native_pending_input_blocks_the_prompt_even_without_a_start_frame() {
    let events = resume_with_barrier("BUSY_STATE", "\"pendingMessageCount\":1", "STATE").await;

    assert!(parked_then_completed(&events), "{events:?}");
}

#[tokio::test]
async fn a_session_switched_by_the_foreign_run_is_rejected_before_the_prompt() {
    let events = resume_with_barrier("START_STATE", "\"isStreaming\":true", "FOREIGN_STATE").await;

    assert!(
        events.iter().any(|event| matches!(
            event,
            AdapterEvent::Ended { error: Some(error), .. } if error.contains("pi opened session")
        )),
        "{events:?}"
    );
    assert!(!events.contains(&AdapterEvent::Parked));
}

#[tokio::test]
async fn dialogs_queued_before_the_state_reply_are_cancelled_as_foreign() {
    let events = resume_with_barrier("DIALOG_STATE", "\"isStreaming\":true", "STATE").await;

    assert!(parked_then_completed(&events), "{events:?}");
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::ApprovalRequested { .. })),
        "{events:?}"
    );
}

#[tokio::test]
async fn an_invalid_native_activity_state_is_rejected_before_the_prompt() {
    let events = resume_with_barrier("BUSY_STATE", "\"pendingMessageCount\":null", "STATE").await;

    assert!(events.iter().any(|event| matches!(
        event,
        AdapterEvent::Ended { error: Some(error), .. } if error.contains("invalid activity state")
    )), "{events:?}");
}
