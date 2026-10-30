use markhor_contract::adapter::{Adapter, AdapterError, TurnImage};
use serde_json::json;

use crate::fake_opencode::{collect, fake, fast_timeouts};

fn png(fake: &crate::fake_opencode::FakeOpenCode, name: &str) -> TurnImage {
    TurnImage {
        path: fake.cwd.join(name),
        mime: "image/png".to_owned(),
        name: name.to_owned(),
    }
}

#[tokio::test]
async fn images_ride_on_the_first_prompt_as_file_urls() {
    let fake = fake("text-turn");
    let image = png(&fake, "shot one.png");
    let mut request = fake.request();

    std::fs::write(&image.path, b"\x89PNG").unwrap();
    request.images = vec![image.clone()];

    let (adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    let uri = format!("file://{}", image.path.display()).replace(' ', "%20");
    let body = &fake.calls("POST", "/api/session/ses_fake1/prompt")[0]["body"];

    assert!(adapter.capabilities().steer);
    assert_eq!(
        *body,
        json!({
            "id": body["id"],
            "text": "Say hello",
            "delivery": "queue",
            "files": [{"uri": uri, "name": "shot one.png"}],
        })
    );
}

#[tokio::test]
async fn a_missing_image_fails_the_start_and_names_the_file() {
    let fake = fake("text-turn");
    let mut request = fake.request();

    request.images = vec![png(&fake, "gone.png")];

    match fake.adapter(fast_timeouts()).start_turn(request) {
        Err(AdapterError::InvalidRequest(reason)) => assert!(reason.contains("gone.png")),
        Err(other) => panic!("wrong error: {other}"),
        Ok(_) => panic!("a turn started without its image"),
    }

    assert!(!fake.log.join("requests.jsonl").exists(), "nothing posted");
}
