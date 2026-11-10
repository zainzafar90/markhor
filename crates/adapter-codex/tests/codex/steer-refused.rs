use markhor_contract::adapter::{AdapterEvent, TurnRequest};
use markhor_contract::context_window::COMPACT_COMMAND;
use markhor_contract::ids::NativeSessionId;

use crate::fake_codex::{FAKE_THREAD, fake};
use crate::steer::{steer, steered};

#[tokio::test]
async fn a_steer_into_a_compact_turn_is_refused_with_its_reason() {
    let fake = fake("turn", "compact-turn.jsonl");
    let request = TurnRequest {
        text: COMPACT_COMMAND.to_owned(),
        native_session_id: NativeSessionId(FAKE_THREAD.into()),
        ..fake.request(true, Some("gpt-5.5"))
    };
    let during = steer("during compact");
    let events = steered(&fake, request, std::slice::from_ref(&during)).await;
    let refusal = events.iter().find_map(|event| match event {
        AdapterEvent::SteerRefused { command_id, reason } => Some((*command_id, reason)),
        _ => None,
    });
    let (command_id, reason) = refusal.expect("the sender was never told");

    assert_eq!(command_id, during.command_id);
    assert!(reason.contains("compact"), "{reason}");
}

#[tokio::test]
async fn a_steer_codex_rejects_reaches_the_sender_with_codexs_words() {
    let fake = fake("turn", "steer-refused.jsonl");
    let late = steer("too late");
    let events = steered(
        &fake,
        fake.request(false, None),
        std::slice::from_ref(&late),
    )
    .await;
    let refused = events.iter().any(|event| {
        matches!(event, AdapterEvent::SteerRefused { command_id, reason }
            if *command_id == late.command_id && reason.starts_with("Codex refused the steer"))
    });

    assert!(refused, "{events:?}");
}

#[tokio::test]
async fn a_steer_a_full_stdin_cannot_take_is_refused_with_the_ones_behind_it() {
    let fake = fake("turn", "steer-taken.jsonl");
    let huge = steer(&"x".repeat(markhor_contract::agent_input_limits::MAX_QUEUED_BYTES + 1));
    let small = steer("small");
    let events = steered(
        &fake,
        fake.request(false, None),
        &[huge.clone(), small.clone()],
    )
    .await;
    let refused: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::SteerRefused { command_id, reason } => Some((*command_id, reason)),
            _ => None,
        })
        .collect();

    assert_eq!(refused.len(), 2, "{events:?}");
    assert_eq!(refused[0].0, huge.command_id);
    assert_eq!(refused[1].0, small.command_id);
    assert!(refused[0].1.contains("too much"), "{}", refused[0].1);
}
