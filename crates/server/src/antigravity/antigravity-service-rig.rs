use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use markhor_adapter_acp::Timeouts;
use markhor_contract::antigravity::{AntigravityStatus, AntigravityView};
use serde_json::json;
use tempfile::TempDir;

use crate::antigravity::config::Config;
use crate::antigravity::error::Limits;
use crate::antigravity::pin::{Pin, Unsupported};
use crate::antigravity::service::Antigravity;
use crate::antigravity::test_kit::{ENTRY, HARNESS, Reply, pin_for, serve, zip_of};

const AGENT: &str = include_str!("../../../adapter-acp/tests/fixtures/fake-antigravity-acp.py");

pub struct Rig {
    pub dir: TempDir,
    pub pin: Pin,
    pub args: Vec<String>,
    pub service: Arc<Antigravity>,
}

pub fn config(dir: &Path, pin: Result<Pin, Unsupported>, args: Vec<String>) -> Config {
    Config {
        data_dir: dir.to_path_buf(),
        pin,
        args,
        limits: Limits::default(),
        timeouts: timeouts(),
        sign_in_wait: Duration::from_secs(20),
        home: None,
        is_loaded: Box::new(|| false),
        on_saved: Box::new(|| {}),
    }
}

pub fn timeouts() -> Timeouts {
    Timeouts {
        initialize: Duration::from_secs(10),
        session_new: Duration::from_secs(10),
        kill_grace: Duration::from_secs(2),
        ..Timeouts::default()
    }
}

pub async fn rig_with(reply: impl FnOnce(Vec<u8>) -> Reply, scenario: serde_json::Value) -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let archive = zip_of(&[(ENTRY, AGENT.as_bytes()), (HARNESS, b"harness")]);
    let pin = pin_for(&serve(reply(archive.clone())).await, &archive, "9.9.9");
    let mut scenario = scenario;

    scenario["marker"] = json!(dir.path().join("signed-in"));
    scenario["log"] = json!(dir.path().join("received.jsonl"));
    scenario["env_log"] = json!(dir.path().join("env.json"));

    let path = dir.path().join("scenario.json");

    std::fs::write(&path, scenario.to_string()).unwrap();

    let args = vec![path.display().to_string()];
    let service = Antigravity::new(config(dir.path(), Ok(pin.clone()), args.clone()));

    Rig {
        dir,
        pin,
        args,
        service,
    }
}

pub async fn rig(scenario: serde_json::Value) -> Rig {
    rig_with(Reply::Whole, scenario).await
}

pub async fn settled(service: &Antigravity) -> AntigravityView {
    for _ in 0..200 {
        let view = service.view().await;

        if !matches!(
            view.status,
            AntigravityStatus::Installing | AntigravityStatus::SigningIn
        ) {
            return view;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    panic!("the job never ended");
}
