#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::folder_files::FolderFiles;
use serde_json::json;

use support::server::TestServer;
use support::workspace::{home, make_repo, new_chat, open_project};

#[tokio::test]
async fn a_reference_repo_lists_its_uncommitted_files_as_changed() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let home = home(&server);
    let repo = make_repo(&home.join("site"));
    let notes = make_repo(&home.join("notes"));

    std::fs::write(notes.join("README.md"), "edited\n").unwrap();
    std::fs::write(notes.join("fresh.md"), "new\n").unwrap();

    let project = open_project(&client, &repo).await;
    let update = json!({ "references": [{ "path": notes.to_str().unwrap() }] });
    let updated = client
        .post(&format!("/v1/projects/{project}/update"), &update)
        .await;

    assert_eq!(updated.status, 200, "{}", updated.body);

    let (chat, _) = new_chat(&client, project, "in_folder").await;
    let id = notes.to_str().unwrap().replace('/', "%2F");
    let reference: FolderFiles = client
        .get(&format!("/v1/conversations/{chat}/files?root_id={id}"))
        .await
        .json();
    let own: FolderFiles = client
        .get(&format!("/v1/conversations/{chat}/files"))
        .await
        .json();

    assert_eq!(reference.changed, ["README.md", "fresh.md"]);
    assert!(own.changed.is_empty());
}
