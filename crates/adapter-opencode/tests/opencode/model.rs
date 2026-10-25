use serde_json::json;
use zenro_contract::adapter::{Adapter, AdapterEvent};
use zenro_contract::ids::NativeSessionId;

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
