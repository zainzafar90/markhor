#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::folder_files::{FileText, FileWriter};
use serde_json::json;

use support::devices::{as_device, owner_device};
use support::server::TestServer;
use support::workspace::{home, make_repo, new_chat, open_project};

#[tokio::test]
async fn a_read_names_the_device_that_saved_and_flags_a_later_outside_change() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let host = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&host, &repo).await;
    let (chat, _) = new_chat(&host, project, "in_folder").await;
    let phone = as_device(&server, &owner_device(&server, "Pixel").await.token);
    let url = format!("/v1/conversations/{chat}/file?path=README.md");
    let opened: FileText = phone.get(&url).await.json();

    assert_eq!(opened.last_writer, None);

    let body = json!({
        "path": "README.md",
        "text": "changed\n",
        "expected_hash": opened.exact.unwrap().hash,
    });
    let saved = phone
        .post(&format!("/v1/conversations/{chat}/file"), &body)
        .await;

    assert_eq!(saved.status, 200, "{}", saved.body);

    let after: FileText = host.get(&url).await.json();

    assert_eq!(
        after.last_writer,
        Some(FileWriter::Device {
            name: "Pixel".to_owned()
        })
    );

    std::fs::write(repo.join("README.md"), "agent was here\n").unwrap();

    let later: FileText = host.get(&url).await.json();

    assert_eq!(later.last_writer, Some(FileWriter::Other));
}
