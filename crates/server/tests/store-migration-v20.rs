#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_server::SCHEMA_VERSION;

use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::{database, hanging_prompt, wait_reconciled};
use support::schema_undo_inputs::undo_v20;
use support::server::TestServer;

/* older runs have no sent text; the receipt stands in */
#[tokio::test]
async fn a_v19_server_gains_run_inputs_and_reconciles_older_runs_by_receipt_text() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let prompt = hanging_prompt("completed:Done", false);
    let command = send_new(&client, chat, &prompt).await;

    wait_status(&client, chat, command, CommandStatus::Running).await;
    server.crash();
    undo_v20(&database(dir.path()));

    let server = TestServer::start(dir.path(), adapter.clone());

    wait_reconciled(&server.client()).await;

    let conn = database(dir.path());
    let version: i64 = conn
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();
    let inputs: i64 = conn
        .query_row("SELECT COUNT(*) FROM run_inputs", [], |row| row.get(0))
        .unwrap();
    let reasons: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM blocks WHERE end_reason IS NOT NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!((inputs, reasons), (0, 0));
    assert_eq!(adapter.reconciles()[0].prompt, prompt);
}

#[tokio::test]
async fn undo_refuses_notices_before_changing_the_schema_or_the_journal() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();

    conn.execute_batch(
        "CREATE TABLE environment (schema_version INTEGER);
         CREATE TABLE journal (seq INTEGER, generation INTEGER, type TEXT, envelope TEXT);",
    )
    .unwrap();

    conn.execute("INSERT INTO environment VALUES (?1)", [SCHEMA_VERSION])
        .unwrap();

    conn.execute(
        "INSERT INTO journal (seq, generation, type, envelope) VALUES (1, 1, 'run.notice', '{}')",
        [],
    )
    .unwrap();

    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| undo_v20(&conn)));
    let (version, notices): (i64, i64) = conn
        .query_row(
            "SELECT (SELECT schema_version FROM environment),
                (SELECT COUNT(*) FROM journal WHERE type = 'run.notice')",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert!(refused.is_err());
    assert_eq!(
        refused.unwrap_err().downcast_ref::<&str>(),
        Some(&"v19 cannot represent run.notice")
    );
    assert_eq!((version, notices), (SCHEMA_VERSION, 1));
}
