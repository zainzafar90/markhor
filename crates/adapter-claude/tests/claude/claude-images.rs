use std::path::PathBuf;

use markhor_contract::adapter::{AdapterError, TurnRequest};
use markhor_contract::turn_input::TurnImage;

use crate::fake_claude::{FakeClaude, collect, fake, fast_timeouts};
use crate::steer::stdin_lines;

/* Claude's API refuses larger inline images */
const INLINE_CAP: usize = 5 * 1024 * 1024;

fn image(fake: &FakeClaude, name: &str, bytes: &[u8]) -> TurnImage {
    let path = fake.cwd.join(name);

    std::fs::write(&path, bytes).unwrap();

    TurnImage {
        path,
        mime: "image/png".to_owned(),
        name: name.to_owned(),
    }
}

fn with_images(fake: &FakeClaude, images: Vec<TurnImage>) -> TurnRequest {
    TurnRequest {
        images,
        ..fake.request(false, None)
    }
}

#[tokio::test]
async fn images_go_in_as_base64_blocks_before_the_text() {
    let fake = fake("replay", "text-turn.jsonl");
    let first = image(&fake, "a.png", b"\x89PNG");
    let second = image(&fake, "b.png", b"\x89PNG!");
    let request = with_images(&fake, vec![first, second.clone()]);
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    let content = &stdin_lines(&fake)[0]["message"]["content"];

    assert_eq!(content[0]["type"], "image");
    assert_eq!(content[0]["source"]["type"], "base64");
    assert_eq!(content[0]["source"]["media_type"], "image/png");
    assert_eq!(content[0]["source"]["data"], "iVBORw==");
    assert_eq!(content[1]["source"]["data"], second.base64().unwrap());
    assert_eq!(content[2]["type"], "text");
    assert_eq!(content[2]["text"], "Say hello");
    assert_eq!(content.as_array().unwrap().len(), 3);
}

#[tokio::test]
async fn a_turn_without_images_keeps_plain_string_content() {
    let fake = fake("replay", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    collect(&mut handle).await;

    assert_eq!(stdin_lines(&fake)[0]["message"]["content"], "Say hello");
}

#[tokio::test]
async fn an_image_over_the_api_cap_refuses_the_turn_before_any_prompt_is_written() {
    let fake = fake("replay", "text-turn.jsonl");
    let big = image(&fake, "big.png", &vec![0; INLINE_CAP + 1]);
    let adapter = fake.adapter(fast_timeouts());
    let started =
        markhor_contract::adapter::Adapter::start_turn(&adapter, with_images(&fake, vec![big]));

    match started {
        Err(AdapterError::InvalidRequest(reason)) => {
            assert!(reason.contains("big.png"), "{reason}");
            assert!(reason.contains("Send as saved paths"), "{reason}");
        }
        Err(other) => panic!("wrong error: {other}"),
        Ok(_) => panic!("an oversized image must not start a turn"),
    }

    assert!(!fake.log.join("pid").exists(), "no agent was spawned");
}

#[tokio::test]
async fn an_unreadable_image_fails_the_turn_start_naming_the_file() {
    let fake = fake("replay", "text-turn.jsonl");
    let missing = TurnImage {
        path: PathBuf::from("/nonexistent/markhor/missing.png"),
        mime: "image/png".to_owned(),
        name: "missing.png".to_owned(),
    };
    let adapter = fake.adapter(fast_timeouts());
    let started =
        markhor_contract::adapter::Adapter::start_turn(&adapter, with_images(&fake, vec![missing]));

    match started {
        Err(AdapterError::InvalidRequest(reason)) => assert!(reason.contains("missing.png")),
        Err(other) => panic!("wrong error: {other}"),
        Ok(_) => panic!("an unreadable image must not start a turn"),
    }

    assert!(!fake.log.join("pid").exists(), "no agent was spawned");
}

#[tokio::test]
async fn an_oversized_image_is_refused_by_validation_before_any_start() {
    let fake = fake("replay", "text-turn.jsonl");
    let big = image(&fake, "big.gif", &vec![0; INLINE_CAP + 1]);
    let adapter = fake.adapter(fast_timeouts());
    let refused =
        markhor_contract::adapter::Adapter::validate_turn(&adapter, &with_images(&fake, vec![big]));

    assert!(matches!(refused, Err(AdapterError::InvalidRequest(_))));
    assert!(!fake.log.join("pid").exists(), "no agent was spawned");
}
