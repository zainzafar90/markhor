#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::session_scan::ImportCandidates;

use support::import::{SESSION, fake_session, project_at};
use support::server::TestServer;
use support::workspace::{home, make_repo};

const OTHER: &str = "0195d1c6-3b3a-7c12-9f00-0000000000bb";

#[tokio::test]
async fn folders_with_agent_sessions_are_listed_and_known_projects_are_marked() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let home = home(&server);
    let (project, known) = project_at(&client, &home, "known").await;
    let fresh = make_repo(&home.join("fresh"));
    let gone = home.join("gone");

    adapter
        .sessions
        .add(fake_session(&known, SESSION, 2_000, 4));
    adapter
        .sessions
        .add(fake_session(&fresh, SESSION, 3_000, 4));
    adapter.sessions.add(fake_session(&fresh, OTHER, 1_000, 4));
    adapter.sessions.add(fake_session(&gone, OTHER, 9_000, 4));

    let found: ImportCandidates = client.get("/v1/import/candidates").await.json();
    let rows: Vec<_> = found
        .candidates
        .iter()
        .map(|row| (row.title.as_str(), row.sessions, row.project_id))
        .collect();

    assert!(!found.host.is_empty());
    assert!(!found.truncated);
    assert_eq!(rows, [("fresh", 2, None), ("known", 1, Some(project))]);
}

fn write_claude_session(account: &str, folder: &std::path::Path, id: &str) {
    let dir = std::path::Path::new(account).join("projects").join("p");
    let line = serde_json::json!({
        "type": "user",
        "cwd": folder,
        "message": { "role": "user", "content": "hi" },
    });

    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(format!("{id}.jsonl")), format!("{line}\n")).unwrap();
}

#[tokio::test]
async fn folders_only_a_registered_account_has_are_listed_with_that_account() {
    let dir = tempfile::tempdir().unwrap();
    let world = support::accounts::start(dir.path());
    let client = world.server.client();
    let home = home(&world.server);
    let (work, spare) = (
        make_repo(&home.join("work")),
        make_repo(&home.join("spare")),
    );
    let first = support::accounts::added(&client, "claude", "Work").await;
    let second = support::accounts::added(&client, "claude", "Spare").await;

    write_claude_session(first["folder"].as_str().unwrap(), &work, SESSION);
    write_claude_session(second["folder"].as_str().unwrap(), &spare, OTHER);

    let found: ImportCandidates = client.get("/v1/import/candidates").await.json();
    let rows: Vec<_> = found
        .candidates
        .iter()
        .map(|row| (row.title.as_str(), row.accounts.clone()))
        .collect();

    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows.contains(&("work", vec!["Work".to_owned()])));
    assert!(rows.contains(&("spare", vec!["Spare".to_owned()])));
}
