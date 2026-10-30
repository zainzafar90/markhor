#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ProjectId;
use markhor_contract::project::ProjectReply;
use serde_json::json;

use support::flow::{journal, of_type};
use support::server::TestServer;
use support::workspace::{error_code, git, home, make_repo, open_project};

#[tokio::test]
async fn create_makes_a_repo_and_replays_or_conflicts_by_body() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let id = ProjectId::new_v7();
    let body = json!({ "project_id": id, "name": "site", "default_harness": "fake" });
    let created = client.post("/v1/projects", &body).await;

    assert_eq!(created.status, 201, "{}", created.body);

    let reply: ProjectReply = created.json();
    let folder = home(&server).join("projects/site");

    assert_eq!(reply.project.path, folder.to_str().unwrap());
    assert_eq!(git(&folder, &["rev-list", "--count", "HEAD"]), "1");
    assert!(reply.project.references.is_empty());

    let again = client.post("/v1/projects", &body).await;

    assert_eq!(again.status, 200);
    assert!(again.json::<ProjectReply>().replayed);

    let renamed = json!({ "project_id": id, "name": "other", "default_harness": "fake" });
    let conflict = client.post("/v1/projects", &renamed).await;

    assert_eq!(
        (conflict.status, error_code(&conflict)),
        (409, "project_id_conflict".into())
    );
    assert!(
        !home(&server).join("projects/other").exists(),
        "conflict touched disk"
    );

    let taken =
        json!({ "project_id": ProjectId::new_v7(), "name": "site", "default_harness": "fake" });

    assert_eq!(
        error_code(&client.post("/v1/projects", &taken).await),
        "path_exists"
    );

    for bad in ["../up", ".hidden", "a/b", ""] {
        let body = json!({ "project_id": ProjectId::new_v7(), "name": bad });

        assert_eq!(
            error_code(&client.post("/v1/projects", &body).await),
            "invalid",
            "{bad}"
        );
    }

    let claude =
        json!({ "project_id": ProjectId::new_v7(), "name": "c", "default_harness": "claude" });

    assert_eq!(
        error_code(&client.post("/v1/projects", &claude).await),
        "unsupported"
    );

    let created_events = of_type(&journal(&client).await, "project.created").len();

    assert_eq!(created_events, 1, "replays journal nothing");
}

#[tokio::test]
async fn open_stays_inside_home() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let home = home(&server);
    let link = home.join("escape");

    std::os::unix::fs::symlink(outside.path(), &link).unwrap();

    let open = |path: String| json!({ "project_id": ProjectId::new_v7(), "path": path });
    let cases = [
        (
            outside.path().to_str().unwrap().to_owned(),
            "path_outside_home",
        ),
        (link.to_str().unwrap().to_owned(), "path_outside_home"),
        (
            home.join("missing").to_str().unwrap().to_owned(),
            "path_not_found",
        ),
        ("relative/path".to_owned(), "invalid"),
    ];

    for (path, code) in cases {
        let reply = client.post("/v1/projects/open", &open(path.clone())).await;

        assert_eq!(error_code(&reply), code, "{path}");
    }

    let plain = home.join("notes");

    std::fs::create_dir_all(&plain).unwrap();

    let first = client
        .post("/v1/projects/open", &open(plain.to_str().unwrap().into()))
        .await;

    assert_eq!(first.status, 201, "{}", first.body);
    assert_eq!(first.json::<ProjectReply>().project.name, "notes");

    let twice = client
        .post("/v1/projects/open", &open(plain.to_str().unwrap().into()))
        .await;

    assert_eq!(error_code(&twice), "project_exists");
}

#[tokio::test]
async fn update_replaces_references_and_checks_each_one() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let home = home(&server);
    let project = make_repo(&home.join("site"));
    let cards = home.join("samples/cards");

    std::fs::create_dir_all(&cards).unwrap();
    std::fs::create_dir_all(project.join("inner")).unwrap();

    let id = open_project(&client, &project).await;
    let path = format!("/v1/projects/{id}/update");
    let refs = json!({ "references": [
        { "path": cards.to_str().unwrap(), "hint": "card patterns are in src/components/cards" },
    ] });
    let updated = client.post(&path, &refs).await;

    assert_eq!(updated.status, 200, "{}", updated.body);

    let reply: ProjectReply = updated.json();

    assert!(!reply.replayed);
    assert_eq!(reply.project.references[0].path, cards.to_str().unwrap());
    assert!(
        client
            .post(&path, &refs)
            .await
            .json::<ProjectReply>()
            .replayed
    );
    assert_eq!(error_code(&client.post(&path, &json!({})).await), "invalid");

    let inside = json!({ "references": [{ "path": project.join("inner").to_str().unwrap() }] });

    assert_eq!(error_code(&client.post(&path, &inside).await), "invalid");

    let twice = json!({ "references": [
        { "path": cards.to_str().unwrap() }, { "path": cards.to_str().unwrap() },
    ] });

    assert_eq!(error_code(&client.post(&path, &twice).await), "invalid");

    let multiline = json!({ "references": [{ "path": cards.to_str().unwrap(), "hint": "a\nb" }] });

    assert_eq!(error_code(&client.post(&path, &multiline).await), "invalid");

    let renamed = client.post(&path, &json!({ "name": "Markhor site" })).await;

    assert_eq!(renamed.json::<ProjectReply>().project.name, "Markhor site");
    assert_eq!(of_type(&journal(&client).await, "project.updated").len(), 2);

    let missing = format!("/v1/projects/{}/update", ProjectId::new_v7());

    assert_eq!(
        error_code(&client.post(&missing, &json!({ "name": "x" })).await),
        "not_found"
    );
}
