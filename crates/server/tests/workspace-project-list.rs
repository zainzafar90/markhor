#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ProjectId;
use markhor_contract::project::ProjectList;
use serde_json::json;

use support::flow::{journal, of_type};
use support::server::TestServer;
use support::workspace::{error_code, home, new_chat, open_project};

#[tokio::test]
async fn list_pages_by_activity_and_filters_by_name() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let home = home(&server);

    for name in ["alpha", "beta", "gamma", "alphabet", "delta"] {
        let folder = home.join(name);

        std::fs::create_dir_all(&folder).unwrap();
        open_project(&client, &folder).await;
    }

    let mut seen = Vec::new();
    let mut cursor = String::new();

    loop {
        let page: ProjectList = client
            .get(&format!("/v1/projects?limit=2{cursor}"))
            .await
            .json();

        assert!(page.projects.len() <= 2);
        seen.extend(page.projects.iter().map(|project| project.name.clone()));

        let Some(next) = page.next_cursor else {
            break;
        };

        cursor = format!("&cursor={next}");
    }

    assert_eq!(seen, ["delta", "alphabet", "gamma", "beta", "alpha"]);

    let found: ProjectList = client.get("/v1/projects?q=ALPHA").await.json();
    let names: Vec<_> = found.projects.iter().map(|p| p.name.as_str()).collect();

    assert_eq!(names, ["alphabet", "alpha"]);
    assert_eq!(
        error_code(&client.get("/v1/projects?cursor=zz").await),
        "invalid"
    );
    assert_eq!(
        error_code(&client.get("/v1/projects?limit=201").await),
        "invalid"
    );
}

#[tokio::test]
async fn remove_waits_for_archived_chats_and_keeps_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let folder = home(&server).join("keep");

    std::fs::create_dir_all(&folder).unwrap();

    let id = open_project(&client, &folder).await;
    let (chat, created) = new_chat(&client, id, "in_folder").await;

    assert_eq!(created.status, 201, "{}", created.body);
    assert_eq!(created.value()["cwd"], folder.to_str().unwrap());

    let remove = format!("/v1/projects/{id}/remove");

    assert_eq!(
        error_code(&client.post(&remove, &json!({})).await),
        "project_not_empty"
    );

    let archive = format!("/v1/conversations/{chat}/archive");

    assert_eq!(client.post(&archive, &json!({})).await.status, 200);
    assert_eq!(client.post(&remove, &json!({})).await.status, 200);
    assert_eq!(client.post(&remove, &json!({})).await.status, 200);
    assert!(folder.is_dir(), "the folder stays");

    let list: ProjectList = client.get("/v1/projects").await.json();

    assert!(list.projects.is_empty());
    assert_eq!(
        error_code(&new_chat(&client, id, "in_folder").await.1),
        "not_found"
    );
    assert_eq!(of_type(&journal(&client).await, "project.removed").len(), 1);
}

#[tokio::test]
async fn clone_refuses_unsafe_urls_and_leaves_nothing_when_it_fails() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let clone = |url: &str| json!({ "project_id": ProjectId::new_v7(), "url": url, "default_harness": "fake" });

    for bad in [
        "file:///etc",
        "-u/x",
        "/tmp/repo",
        "ext::sh -c id",
        "git@host:-oProxy=x",
    ] {
        assert_eq!(
            error_code(&client.post("/v1/projects/clone", &clone(bad)).await),
            "invalid",
            "{bad}"
        );
    }

    let failed = client
        .post(
            "/v1/projects/clone",
            &clone("https://127.0.0.1:9/nothing.git"),
        )
        .await;

    assert_eq!(error_code(&failed), "git_failed", "{}", failed.body);
    assert!(
        !home(&server).join("projects/nothing").exists(),
        "half clone removed"
    );

    let list: ProjectList = client.get("/v1/projects").await.json();

    assert!(list.projects.is_empty());
}

#[tokio::test]
async fn clone_parent_follows_the_open_folder_rules() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let file = home(&server).join("plain.txt");

    std::fs::write(&file, "x").unwrap();

    let clone = |parent: &str| {
        json!({
            "project_id": ProjectId::new_v7(),
            "url": "https://127.0.0.1:9/nothing.git",
            "default_harness": "fake",
            "parent_path": parent,
        })
    };

    for (parent, code) in [
        ("relative/dir", "invalid"),
        ("/", "path_outside_home"),
        (
            home(&server).join("missing").to_str().unwrap(),
            "path_not_found",
        ),
        (file.to_str().unwrap(), "path_not_found"),
    ] {
        assert_eq!(
            error_code(&client.post("/v1/projects/clone", &clone(parent)).await),
            code,
            "{parent}"
        );
    }

    let into = home(&server).join("elsewhere");

    std::fs::create_dir_all(&into).unwrap();

    let failed = client
        .post("/v1/projects/clone", &clone(into.to_str().unwrap()))
        .await;

    assert_eq!(error_code(&failed), "git_failed", "{}", failed.body);
    assert!(!into.join("nothing").exists(), "half clone removed there");
}
