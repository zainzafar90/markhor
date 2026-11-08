/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/AcpRegistryAdapterV2.test.ts */
use std::time::Duration;

use markhor_contract::adapter::{Adapter, TurnEndStatus};
use serde_json::json;
use tokio::time::timeout;

use crate::fake_acp::{FakeAcp, ended, run_to_end, start};

fn scenario(grouped: bool) -> serde_json::Value {
    json!({
        "model_config": {
            "id": "model-option",
            "current": "fast",
            "available": ["fast", "deep", "deep"],
            "grouped": grouped,
        },
        "prompt": [],
    })
}

#[tokio::test]
async fn a_model_option_is_switched_with_its_own_config_id() {
    for grouped in [false, true] {
        let fake = FakeAcp::new(scenario(grouped));
        let mut request = fake.request("hi");

        request.model = Some("deep".to_owned());

        let (_adapter, mut handle) = start(&fake, request);

        assert_eq!(
            ended(&run_to_end(&mut handle).await).0,
            TurnEndStatus::Completed
        );
        assert_eq!(
            fake.methods(),
            [
                "initialize",
                "session/new",
                "session/set_config_option",
                "session/prompt"
            ]
        );

        let params = &fake.received()[2]["params"];

        assert_eq!(params["configId"], "model-option");
        assert_eq!(params["value"], "deep");
        assert_eq!(params["sessionId"], "agent-session-1");
    }
}

#[tokio::test]
async fn a_model_the_option_never_offered_fails_the_turn() {
    let fake = FakeAcp::new(scenario(false));
    let mut request = fake.request("hi");

    request.model = Some("nope".to_owned());

    let (_adapter, mut handle) = start(&fake, request);
    let (status, error) = ended(&run_to_end(&mut handle).await);

    assert_eq!(status, TurnEndStatus::Failed);
    assert!(error.unwrap().contains("nope"));
    assert!(!fake.methods().contains(&"session/prompt".to_owned()));
}

#[tokio::test]
async fn the_model_list_comes_from_the_option_without_repeats() {
    let fake = FakeAcp::new(scenario(true));
    let reply = fake.adapter().probe_models(&fake.cwd);
    let probed = timeout(Duration::from_secs(20), reply)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let ids: Vec<_> = probed
        .models
        .iter()
        .map(|model| model.id.as_str())
        .collect();

    assert_eq!(ids, ["fast", "deep"]);
    assert!(probed.models[0].is_default);
}
