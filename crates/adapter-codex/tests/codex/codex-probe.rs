use std::path::PathBuf;

use markhor_adapter_codex::{CodexAdapter, Timeouts};
use markhor_contract::adapter::{Adapter, ProbeError};
use markhor_contract::model_list::{ModelInfo, ModelSource};
use serde_json::json;

use crate::fake_codex::{fake, fast_timeouts, group_gone};

fn model(id: &str, label: &str, is_default: bool, efforts: &[&str]) -> ModelInfo {
    ModelInfo {
        id: id.into(),
        label: label.into(),
        is_default,
        efforts: Some(efforts.iter().map(|e| e.to_string()).collect()),
        context_window: None,
        accepts_images: None,
    }
}

#[tokio::test]
async fn models_page_through_cursors_skip_hidden_and_reap_the_server() {
    let fake = fake("probe", "probe-models.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let probed = adapter.probe_models(&fake.cwd).await.unwrap().unwrap();
    let sent = fake.sent();
    let cursors: Vec<_> = sent
        .iter()
        .filter(|line| line["method"] == "model/list")
        .map(|line| line["params"]["cursor"].clone())
        .collect();

    assert_eq!(probed.source, ModelSource::Agent);
    assert_eq!(
        probed.models,
        [
            ModelInfo {
                accepts_images: Some(true),
                ..model(
                    "gpt-5.5-codex",
                    "GPT-5.5 Codex",
                    true,
                    &["low", "medium", "high"]
                )
            },
            ModelInfo {
                accepts_images: Some(false),
                ..model("gpt-5.5", "GPT-5.5", false, &["xhigh"])
            },
        ]
    );
    assert_eq!(cursors, [json!(null), json!("page-2")]);
    assert!(sent.iter().all(|line| line["method"] != "turn/start"));
    assert!(group_gone(fake.logged_pid("pid")).await);
}

#[tokio::test]
async fn limits_read_the_account_then_the_rate_limits() {
    let fake = fake("probe", "probe-limits.jsonl");
    let adapter = fake.adapter(fast_timeouts());
    let limits = adapter.probe_limits(&fake.cwd).await.unwrap().unwrap();
    let methods: Vec<_> = fake
        .sent()
        .iter()
        .map(|line| line["method"].clone())
        .collect();

    assert_eq!(
        methods,
        [
            json!("initialize"),
            json!("initialized"),
            json!("account/read"),
            json!("account/rateLimits/read"),
        ]
    );
    assert_eq!(limits.plan.as_deref(), Some("plus"));
    assert_eq!(limits.windows.len(), 3);
}

#[tokio::test]
async fn a_missing_binary_is_unavailable_not_a_failure() {
    let adapter = CodexAdapter::new(
        Some(PathBuf::from("/nonexistent/codex")),
        Timeouts::default(),
    );
    let answer = adapter.probe_models(&std::env::temp_dir()).await.unwrap();

    assert!(matches!(answer, Err(ProbeError::Unavailable(_))));
}
