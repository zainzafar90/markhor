#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use serde_json::{Value, json};

use support::flow::{page, send_new, wait_status};
use support::import::{SESSION, agent_project, fake_session, import, project_at};
use support::server::TestServer;
use support::workspace::home;

const OTHER: &str = "0195d1c6-3b3a-7c12-9f00-0000000000bb";

async fn sessions(client: &support::client::Client, project: impl std::fmt::Display) -> Value {
    client
        .get(&format!("/v1/projects/{project}/sessions?harness=fake"))
        .await
        .value()
}

#[tokio::test]
async fn a_project_lists_its_sessions_newest_first_and_marks_the_imported_one() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;

    adapter.sessions.add(fake_session(&repo, SESSION, 2_000, 4));
    adapter.sessions.add(fake_session(&repo, OTHER, 1_000, 4));
    adapter
        .sessions
        .add(fake_session(&repo.with_file_name("x"), OTHER, 3_000, 4));

    let chat = ConversationId::new_v7();

    assert_eq!(
        import(&client, project, "fake", SESSION, chat).await.status,
        201
    );

    let list = sessions(&client, project).await;
    let rows = list["sessions"].as_array().unwrap();

    assert!(!list["host"].as_str().unwrap().is_empty());
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["native_session_id"], SESSION);
    assert_eq!(rows[0]["conversation_id"], json!(chat));
    assert_eq!(rows[1]["conversation_id"], Value::Null);
}

#[tokio::test]
async fn importing_one_session_from_two_devices_gives_one_chat() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;
    let (first, second) = (ConversationId::new_v7(), ConversationId::new_v7());

    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 4));

    let one = import(&client, project, "fake", SESSION, first).await;
    let two = import(&client, project, "fake", SESSION, second).await;
    let again = import(&client, project, "fake", SESSION, first).await;
    let chats = client.get("/v1/conversations").await.value();

    assert_eq!(one.status, 201);
    assert_eq!(
        (two.status, two.value()["conversation_id"].clone()),
        (200, json!(first))
    );
    assert_eq!(two.value()["already_imported"], true);
    assert_eq!(again.value()["replayed"], true);
    assert_eq!(chats["conversations"].as_array().unwrap().len(), 1);
    assert_eq!(
        adapter.sessions.reads(),
        1,
        "repeats never re-read the files"
    );
}

#[tokio::test]
async fn the_imported_chat_shows_the_tail_and_counts_what_it_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;
    let chat = ConversationId::new_v7();

    adapter
        .sessions
        .add(fake_session(&repo, SESSION, 1_000, 500));
    import(&client, project, "fake", SESSION, chat).await;

    let status = client
        .get(&format!("/v1/conversations/{chat}/import"))
        .await
        .value();
    let blocks = page(&client, chat).await.blocks;

    assert_eq!(status["import"]["shown"], 201);
    assert_eq!(status["import"]["skipped"], 299);
    assert_eq!(status["import"]["terminal_active"], false);
    assert!(matches!(
        &blocks[0].kind,
        BlockKind::UserText {
            status: CommandStatus::Completed,
            ..
        }
    ));
    assert_eq!(blocks.len(), 100, "first page of the 201 imported messages");
}

#[tokio::test]
async fn the_first_send_resumes_the_same_native_id_for_claude_and_codex() {
    let dir = tempfile::tempdir().unwrap();
    let claude = FakeAdapter::new(Barriers::new());
    let codex = FakeAdapter::new(claude.barriers());
    let fakes = vec![
        (Harness::Claude, claude.clone()),
        (Harness::Codex, codex.clone()),
    ];
    let server = TestServer::start_harnesses(dir.path(), fakes);
    let client = server.client();
    let (project, repo) = agent_project(&client, &home(&server), "claude").await;

    for (fake, name) in [(&claude, "claude"), (&codex, "codex")] {
        let chat = ConversationId::new_v7();

        fake.sessions.add(fake_session(&repo, SESSION, 1_000, 4));
        assert_eq!(
            import(&client, project, name, SESSION, chat).await.status,
            201
        );

        let command = send_new(&client, chat, "keep going").await;

        wait_status(&client, chat, command, CommandStatus::Completed).await;

        let start = fake.starts().remove(0);

        assert!(start.resume, "{name}: --resume, never --session-id");
        assert_eq!(start.native_session_id.0, SESSION, "{name}");
    }
}
