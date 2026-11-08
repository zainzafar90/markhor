use markhor_contract::adapter::{Adapter, AdapterError, TurnImage, TurnRequest};
use serde_json::json;

use crate::fake_pi::{FakePi, collect, fake, fast_timeouts};

fn image(fake: &FakePi, name: &str, bytes: Option<&[u8]>) -> TurnImage {
    let path = fake.root.path().join(name);

    if let Some(bytes) = bytes {
        std::fs::write(&path, bytes).unwrap();
    }

    TurnImage {
        path,
        mime: "image/png".to_owned(),
        name: name.to_owned(),
    }
}

fn with_images(fake: &FakePi, images: Vec<TurnImage>) -> TurnRequest {
    TurnRequest {
        images,
        ..fake.request(false, None)
    }
}

#[tokio::test]
async fn images_ride_the_first_prompt_as_base64_with_their_mime() {
    let fake = fake("turn", "text-turn.jsonl");
    let png = image(&fake, "shot.png", Some(b"\x89PNG"));
    let (_adapter, mut handle) = fake.start(fast_timeouts(), with_images(&fake, vec![png]));

    collect(&mut handle).await;

    let prompt = &fake.prompts()[0];

    assert_eq!(prompt["message"], "Say hello");
    assert_eq!(prompt["streamingBehavior"], "followUp");
    assert_eq!(
        prompt["images"],
        json!([{ "type": "image", "data": "iVBORw==", "mimeType": "image/png" }])
    );
}

#[tokio::test]
async fn a_turn_without_images_sends_no_images_key() {
    let fake = fake("turn", "text-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));

    collect(&mut handle).await;

    assert!(fake.prompts()[0].get("images").is_none());
}

#[tokio::test]
async fn an_unreadable_image_fails_the_start_by_name_before_pi_spawns() {
    let fake = fake("turn", "text-turn.jsonl");
    let gone = image(&fake, "gone.png", None);
    let adapter = fake.adapter(fast_timeouts());

    let Err(AdapterError::InvalidRequest(error)) =
        adapter.start_turn(with_images(&fake, vec![gone]))
    else {
        panic!("an unreadable image started a turn");
    };

    assert!(error.contains("gone.png"), "{error}");
    assert!(!fake.log.join("args").exists(), "pi was spawned");
}
