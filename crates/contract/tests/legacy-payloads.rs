#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;
use std::path::PathBuf;

use markhor_contract::model_list::ModelsReply;
use serde::de::DeserializeOwned;

fn legacy<T: DeserializeOwned>(name: &str) -> T {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/legacy")
        .join(format!("{name}.json"));

    serde_json::from_str(&fs::read_to_string(path).unwrap())
        .unwrap_or_else(|error| panic!("{name} does not parse: {error}"))
}

#[test]
fn a_model_list_without_a_window_still_parses() {
    let reply: ModelsReply = legacy("reply-models-before-window");
    let models = reply.agents[0].models.as_ref().unwrap();

    assert_eq!(models[0].context_window, None);
    assert_eq!(models[0].accepts_images, None);
}
