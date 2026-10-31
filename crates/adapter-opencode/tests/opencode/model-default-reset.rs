use markhor_contract::adapter::{Adapter, AdapterEvent};
use markhor_contract::ids::NativeSessionId;
use serde_json::json;

use crate::fake_opencode::{collect, fake, fast_timeouts};

const SET_MODEL: &str = "/api/session/ses_existing7/model";

#[tokio::test]
async fn default_after_an_explicit_model_resets_the_resumed_session() {
    let fake = fake("text-turn");
    let adapter = fake.adapter(fast_timeouts());
    let mut started = Vec::new();

    for model in [Some("opencode/big"), None] {
        let mut request = fake.request();

        request.resume = true;
        request.native_session_id = NativeSessionId("ses_existing7".into());
        request.model = model.map(str::to_owned);

        let mut handle = adapter.start_turn(request).unwrap();

        started.push(collect(&mut handle).await.remove(0));
    }

    let applied: Vec<_> = fake
        .calls("POST", SET_MODEL)
        .into_iter()
        .map(|call| call["body"]["model"].clone())
        .collect();

    assert_eq!(
        applied,
        [
            json!({"providerID": "opencode", "id": "big"}),
            json!({"providerID": "opencode", "id": "base"}),
        ]
    );
    assert_eq!(
        started[1],
        AdapterEvent::SessionStarted {
            native_session_id: NativeSessionId("ses_existing7".into()),
            model: "opencode/base".into(),
        }
    );
}

#[tokio::test]
async fn a_default_reset_reads_the_default_of_the_chats_own_folder_on_a_shared_server() {
    let fake = fake("text-turn");
    let first = fake.cwd.canonicalize().unwrap();
    let second = first.parent().unwrap().join("project-b");

    std::fs::create_dir(&second).unwrap();

    let second = second.canonicalize().unwrap();
    let config_path = fake.cwd.join("fake-opencode.json");
    let mut config: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&config_path).unwrap()).unwrap();

    config["defaults"] = json!({
        first.display().to_string(): "alpha",
        second.display().to_string(): "beta",
    });
    std::fs::write(&config_path, config.to_string()).unwrap();

    let adapter = fake.adapter(fast_timeouts());

    for folder in [&first, &second] {
        let mut request = fake.request();

        request.cwd = folder.display().to_string();
        request.resume = true;
        request.native_session_id = NativeSessionId("ses_existing7".into());

        let mut handle = adapter.start_turn(request).unwrap();

        collect(&mut handle).await;
    }

    let applied: Vec<_> = fake
        .calls("POST", SET_MODEL)
        .into_iter()
        .map(|call| call["body"]["model"]["id"].clone())
        .collect();

    assert_eq!(applied, [json!("alpha"), json!("beta")]);
    assert_eq!(fake.calls("GET", "/api/info").len(), 1, "one shared server");
}
