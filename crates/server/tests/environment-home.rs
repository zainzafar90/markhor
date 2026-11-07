#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::reply::EnvironmentInfo;
use support::server::TestServer;

#[tokio::test]
async fn the_environment_reports_the_servers_home_folder() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let info: EnvironmentInfo = server.client().get("/v1/environment").await.json();
    let home = std::fs::canonicalize(dir.path().join("home")).unwrap();

    assert_eq!(info.home_dir.as_deref(), home.to_str());
}
