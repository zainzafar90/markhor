use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use markhor_adapter_fake::Barriers;
use markhor_contract::harness::Harness;
use serde_json::json;

use crate::support::agent_cli::{Fakes, fake, server};
use crate::support::client::{Client, HttpReply};
use crate::support::server::TestServer;

pub fn codex_body(version_file: &Path, update: &str) -> String {
    let version = version_file.display();

    format!(
        "case \"$1\" in\n--version) echo \"codex-cli $(cat '{version}')\";;\nlogin) echo 'Logged in using ChatGPT';;\nupdate) {update};;\nesac"
    )
}

pub fn slow_success(version_file: &Path) -> String {
    format!(
        "echo Downloading; sleep 1.5; echo 0.200.0 > '{}'; echo Installed",
        version_file.display()
    )
}

pub fn held_success(version_file: &Path) -> String {
    format!(
        "echo Downloading; while [ ! -f '{}' ]; do sleep 0.01; done; echo 0.200.0 > '{}'; echo Installed",
        version_file.with_extension("release").display(),
        version_file.display()
    )
}

pub async fn start(client: &Client) -> HttpReply {
    client.post("/v1/agents/codex/update", &json!({})).await
}

pub struct World {
    _root: tempfile::TempDir,
    pub fakes: Fakes,
    pub barriers: Arc<Barriers>,
    pub server: TestServer,
}

impl World {
    pub fn release_update(&self) {
        std::fs::write(self.fakes.dir.parent().unwrap().join("codex.release"), "go").unwrap();
    }
}

pub fn world(update: impl Fn(&Path) -> String, update_limit: Duration) -> World {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());
    let version_file = root.path().join("codex.version");

    std::fs::write(&version_file, "0.150.0\n").unwrap();
    fakes.install("codex", &codex_body(&version_file, &update(&version_file)));

    let mut config = fakes.config(Vec::new());

    config.update_limit = update_limit;

    let codex = fake(Harness::Codex);
    let barriers = codex.1.barriers();
    let server = server(root.path(), &[codex], config);

    World {
        _root: root,
        fakes,
        barriers,
        server,
    }
}
