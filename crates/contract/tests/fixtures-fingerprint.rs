#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;

use markhor_contract::command::{CommandKind, fingerprint};
use markhor_contract::ids::{ConversationId, RunId};
use serde_json::Value;

fn read_fixture(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(format!("{name}.json"));

    serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
}

#[test]
fn fingerprints_match_vectors() {
    for name in ["fingerprint-vector", "fingerprint-vector-unicode"] {
        let vector = read_fixture(name);

        let conversation_id: ConversationId =
            serde_json::from_value(vector["conversation_id"].clone()).unwrap();

        let kind: CommandKind = serde_json::from_value(vector["kind"].clone()).unwrap();

        let run_id: Option<RunId> =
            serde_json::from_value(vector["expected_run_id"].clone()).unwrap();

        let actual = fingerprint(
            conversation_id,
            kind,
            vector["text"].as_str().unwrap(),
            vector["model"].as_str(),
            run_id,
        );

        assert_eq!(actual, vector["fingerprint"].as_str().unwrap(), "{name}");
    }
}
