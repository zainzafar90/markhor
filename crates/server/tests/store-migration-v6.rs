#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, QUESTION_DIRECTIVE};
use markhor_contract::command::CommandStatus;
use markhor_contract::question::QuestionStatus;
use markhor_server::SCHEMA_VERSION;

use support::flow::{create_conversation, page, send_new, wait_status};
use support::question::{answer, pick, question_status, wait_question};
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

/* v7 only added this table */
const BACK_TO_V6: &str = "
DROP TABLE questions;
UPDATE environment SET schema_version = 6;
";

#[tokio::test]
async fn a_v6_database_gains_questions_and_keeps_history() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let old = create_conversation(&client).await;
    let command = send_new(&client, old, "before the migration").await;

    wait_status(&client, old, command, CommandStatus::Completed).await;
    server.stop();
    let old_database = database(dir.path());

    undo_to(&old_database, 7);
    old_database.execute_batch(BACK_TO_V6).unwrap();
    drop(old_database);

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();

    assert_eq!(page(&client, old).await.blocks.len(), 3);

    let fresh = create_conversation(&client).await;
    let command = send_new(&client, fresh, &format!("{QUESTION_DIRECTIVE} migrated")).await;
    let question_id = wait_question(&client, fresh).await;

    assert_eq!(
        answer(&client, question_id, &pick(&["Vitest"]))
            .await
            .status,
        200
    );
    wait_status(&client, fresh, command, CommandStatus::Completed).await;
    assert_eq!(
        question_status(&client, fresh).await,
        QuestionStatus::Answered
    );

    let (version, questions): (i64, i64) = database(dir.path())
        .query_row(
            "SELECT (SELECT schema_version FROM environment), (SELECT COUNT(*) FROM questions)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
    assert_eq!(questions, 1);
}
