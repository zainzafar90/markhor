#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::command::CommandStatus;
use zenro_server::SCHEMA_VERSION;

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
