#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script, Step};
use markhor_contract::adapter::AdapterEvent;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{ConversationId, NativeSessionId};
use rusqlite::Connection;
use support::control::reached;
use support::flow::{create_conversation, send_new, wait_status};
use support::import::{SESSION, fake_session, import, project_at};
use support::recovery::database;
use support::server::TestServer;
use support::workspace::{error_code, home};

fn started(session: &str) -> Step {
    Step::Emit(AdapterEvent::SessionStarted {
        native_session_id: NativeSessionId(session.to_owned()),
        model: "fake".to_owned(),
    })
}

fn chat_count(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM conversations", [], |row| row.get(0))
        .unwrap()
}

fn owner_of(conn: &Connection, session: &str) -> String {
    conn.query_row(
        "SELECT conversation_id FROM native_session_owners WHERE native_session_id = ?1",
        [session],
        |row| row.get(0),
    )
    .unwrap()
}

#[tokio::test]
async fn an_import_racing_a_first_start_makes_one_chat() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;
    let chat = create_conversation(&client).await;

    adapter.push_script(
        Script::new()
            .barrier(Point::MidStream)
            .step(started(SESSION))
            .text("hello")
            .completed(),
    );
    barriers.arm(Point::MidStream);

    let command = send_new(&client, chat, "start").await;

    reached(&barriers, Point::MidStream).await;
    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 2));

    let early = import(&client, project, "fake", SESSION, ConversationId::new_v7()).await;

    assert_eq!(
        (early.status, error_code(&early)),
        (409, "run_active".to_owned()),
        "{}",
        early.body
    );

    barriers.release(Point::MidStream);
    wait_status(&client, chat, command, CommandStatus::Completed).await;

    let late = import(&client, project, "fake", SESSION, ConversationId::new_v7()).await;

    assert_eq!(late.value()["conversation_id"], chat.to_string());
    assert_eq!(chat_count(&database(dir.path())), 1);
    assert_eq!(owner_of(&database(dir.path()), SESSION), chat.to_string());
}

#[tokio::test]
async fn an_import_waits_while_a_started_chat_holds_a_pending_cut() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;
    let chat = create_conversation(&client).await;

    adapter.push_script(
        Script::new()
            .barrier(Point::MidStream)
            .step(started(SESSION))
            .completed(),
    );
    barriers.arm(Point::MidStream);
    send_new(&client, chat, "start").await;
    reached(&barriers, Point::MidStream).await;

    database(dir.path())
        .execute(
            "UPDATE conversations SET resume_session_id = 'old', cut = '{}'
             WHERE conversation_id = ?1",
            [chat.to_string()],
        )
        .unwrap();
    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 2));

    let early = import(&client, project, "fake", SESSION, ConversationId::new_v7()).await;

    assert_eq!(
        (early.status, error_code(&early)),
        (409, "run_active".to_owned()),
        "{}",
        early.body
    );
    barriers.release(Point::MidStream);
}

#[tokio::test]
async fn a_session_kept_by_an_agent_switch_stays_with_its_chat() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;
    let first = create_conversation(&client).await;
    let conn = database(dir.path());

    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 2));
    conn.execute(
        "UPDATE conversations SET harness = 'fake' WHERE conversation_id = ?1",
        [first.to_string()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO native_session_owners (harness, native_session_id, conversation_id)
         VALUES ('fake', ?2, ?1)",
        [first.to_string(), SESSION.to_owned()],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO chat_sessions (conversation_id, harness, acp_agent, native_session_id)
         VALUES (?1, 'fake', '', ?2)",
        [first.to_string(), SESSION.to_owned()],
    )
    .unwrap();

    let rival = import(&client, project, "fake", SESSION, ConversationId::new_v7()).await;

    assert_eq!(rival.status, 409, "{}", rival.body);
    assert_eq!(owner_of(&conn, SESSION), first.to_string());
}

#[tokio::test]
async fn a_first_start_on_an_imported_session_leaves_the_importer_owning_it() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (project, repo) = project_at(&client, &home(&server), "app").await;
    let imported = ConversationId::new_v7();

    adapter.sessions.add(fake_session(&repo, SESSION, 1_000, 2));
    assert_eq!(
        import(&client, project, "fake", SESSION, imported)
            .await
            .status,
        201
    );

    let rival = create_conversation(&client).await;

    adapter.push_script(Script::new().step(started(SESSION)).completed());

    let command = send_new(&client, rival, "start").await;

    wait_status(&client, rival, command, CommandStatus::Completed).await;
    assert_eq!(
        owner_of(&database(dir.path()), SESSION),
        imported.to_string()
    );
}
