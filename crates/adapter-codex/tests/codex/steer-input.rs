use markhor_adapter_codex::Timeouts;
use markhor_contract::adapter::{Adapter, AdapterError, TurnImage, TurnRequest};
use markhor_contract::context_window::COMPACT_COMMAND;
use markhor_contract::ids::NativeSessionId;
use serde_json::json;

use crate::fake_codex::{FAKE_THREAD, FakeCodex, collect, fake, fast_timeouts};
use crate::steer::{delivered, steer, steer_lines, steered};

fn with_image(fake: &FakeCodex, path: std::path::PathBuf) -> TurnRequest {
    TurnRequest {
        images: vec![TurnImage {
            path,
            mime: "image/png".to_owned(),
            name: "shot.png".to_owned(),
        }],
        ..fake.request(false, None)
    }
}

#[tokio::test]
async fn steer_is_never_sent_until_turn_started_names_the_turn() {
    let fake = fake("turn", "steer-unstarted.jsonl");
    let events = steered(&fake, fake.request(false, None), &[steer("early")]).await;

    assert!(steer_lines(&fake).is_empty());
    assert!(delivered(&events).is_empty(), "the server requeues it");
}

#[tokio::test]
async fn a_steer_refused_for_size_holds_back_the_ones_behind_it() {
    let fake = fake("turn", "steer-taken.jsonl");
    let huge = "x".repeat(markhor_contract::agent_input_limits::MAX_QUEUED_BYTES + 1);
    let events = steered(
        &fake,
        fake.request(false, None),
        &[steer(&huge), steer("small")],
    )
    .await;

    assert!(steer_lines(&fake).is_empty(), "no steer may jump the queue");
    assert!(delivered(&events).is_empty(), "the server requeues both");
}

#[tokio::test]
async fn steer_into_a_compact_turn_is_only_logged() {
    let fake = fake("turn", "compact-turn.jsonl");
    let request = TurnRequest {
        text: COMPACT_COMMAND.to_owned(),
        native_session_id: NativeSessionId(FAKE_THREAD.into()),
        ..fake.request(true, Some("gpt-5.5"))
    };

    let events = steered(&fake, request, &[steer("during compact")]).await;

    assert!(
        steer_lines(&fake).is_empty(),
        "Codex refuses compact steers"
    );
    assert!(delivered(&events).is_empty());
}

#[tokio::test]
async fn images_ride_turn_start_as_data_urls_after_the_text() {
    let fake = fake("turn", "text-turn.jsonl");
    let path = fake.cwd.join("stored-image");

    std::fs::write(&path, b"\x89PNG").unwrap();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), with_image(&fake, path));

    collect(&mut handle).await;

    let start = fake
        .sent()
        .into_iter()
        .find(|line| line["method"] == "turn/start")
        .unwrap();

    assert_eq!(
        start["params"]["input"],
        json!([
            { "type": "text", "text": "Say hello", "text_elements": [] },
            { "type": "image", "url": "data:image/png;base64,iVBORw==" },
        ])
    );
}

#[tokio::test]
async fn unreadable_image_fails_the_start_naming_the_file() {
    let fake = fake("turn", "text-turn.jsonl");
    let request = with_image(&fake, fake.cwd.join("missing"));
    let started = fake.adapter(Timeouts::default()).start_turn(request);

    match started {
        Err(AdapterError::InvalidRequest(reason)) => assert!(reason.contains("shot.png")),
        Err(other) => panic!("wrong error: {other}"),
        Ok(_) => panic!("a turn started without its image"),
    }

    assert!(!fake.log.join("pid").exists(), "codex was never spawned");
}
