/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/testkit/fixtures/opencode2_command/opencode_transcript.ndjson */
use markhor_contract::adapter::Adapter;
use serde_json::json;

use crate::fake_opencode::{collect, fake, fast_timeouts};

fn listed(provider: &str, id: &str) -> serde_json::Value {
    json!([{ "id": id, "modelID": id, "providerID": provider, "name": id, "enabled": true }])
}

#[tokio::test]
async fn a_running_server_lists_models_for_the_asked_folder_not_its_own() {
    let fake = fake("text-turn");
    let first = fake.cwd.canonicalize().unwrap();
    let second = first.parent().unwrap().join("project-b");

    std::fs::create_dir(&second).unwrap();

    let second = second.canonicalize().unwrap();
    let config_path = fake.cwd.join("fake-opencode.json");
    let mut config: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&config_path).unwrap()).unwrap();

    config["models_by_dir"] = json!({
        first.display().to_string(): listed("opencode", "alpha"),
        second.display().to_string(): listed("openrouter", "beta"),
    });
    std::fs::write(&config_path, config.to_string()).unwrap();

    let adapter = fake.adapter(fast_timeouts());
    let mut handle = adapter.start_turn(fake.request()).unwrap();

    collect(&mut handle).await;

    let mut ids = Vec::new();

    for folder in [&first, &second] {
        let probed = adapter.probe_models(folder).await.unwrap().unwrap();

        ids.push(probed.models[0].id.clone());
    }

    assert_eq!(ids, ["opencode/alpha", "openrouter/beta"]);
    assert_eq!(fake.calls("GET", "/api/info").len(), 1, "one shared server");
}
