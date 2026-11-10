#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::project_script::ProjectScripts;
use markhor_server::SCHEMA_VERSION;
use serde_json::json;

use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::script_flow::{script, set_scripts};
use support::server::TestServer;
use support::workspace::{home, make_repo, open_project};

#[tokio::test]
async fn a_v16_server_gains_empty_scripts_and_favourites_and_keeps_its_projects() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let project = open_project(&client, &make_repo(&home(&server).join("site"))).await;
    let star = json!({ "harness": "fake", "model": "fast", "favourite": true });

    set_scripts(&client, project, json!([script("test", "true", 5)])).await;
    client.post("/v1/models/favourites", &star).await;
    server.stop();
    undo_to(&database(dir.path()), 16);

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let scripts: ProjectScripts = client
        .get(&format!("/v1/projects/{project}/scripts"))
        .await
        .json();
    let favourites = client.get("/v1/models/favourites").await.value();
    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert!(scripts.scripts.is_empty());
    assert_eq!(favourites["favourites"], json!([]));
    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(
        set_scripts(&client, project, json!([script("dev", "true", 5)]))
            .await
            .status,
        200
    );
}
