#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;
use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{CommandId, ConversationId};
use rusqlite::Connection;

use support::binary::{markhor_cli, text};
use support::bookmark::{block_id, chat_with_turns};
use support::flow::{send_new, wait_status};
use support::recovery::database;
use support::rewind::{fork, rewind, shown, undo};
use support::server::TestServer;

const TABLES: [&str; 5] = [
    "SELECT block_id, ordinal, rewind_id FROM blocks ORDER BY conversation_id, ordinal",
    "SELECT conversation_id, cut FROM conversations ORDER BY conversation_id",
    "SELECT rewind_id, conversation_id, drops_run, from_ordinal, turns, restore_id,
        files_restored, prior_cut, state FROM rewinds ORDER BY rewind_id",
    "SELECT run_id, conversation_id, turn_ref FROM run_native_turns ORDER BY run_id",
    "SELECT conversation_id, source_conversation_id, source_run_id FROM forks ORDER BY 1",
];

/* everything a rewind or fork writes */
const WIPE: &str = "
DELETE FROM rewinds;
DELETE FROM forks;
DELETE FROM run_native_turns;
UPDATE blocks SET rewind_id = 'wiped';
UPDATE conversations SET cut = '{\"kind\":\"wiped\"}';
";

fn rows_of(conn: &Connection, sql: &str) -> Vec<String> {
    let mut statement = conn.prepare(sql).unwrap();
    let columns = statement.column_count();

    statement
        .query_map([], |row| {
            let cells: Vec<String> = (0..columns)
                .map(|at| {
                    row.get::<_, rusqlite::types::Value>(at)
                        .map(|value| format!("{value:?}"))
                })
                .collect::<Result<_, _>>()?;

            Ok(cells.join("|"))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn state_of(conn: &Connection) -> Vec<Vec<String>> {
    TABLES.iter().map(|sql| rows_of(conn, sql)).collect()
}

async fn rebuild(data_dir: &Path) {
    let args: [&OsStr; 3] = ["rebuild".as_ref(), "--data-dir".as_ref(), data_dir.as_ref()];
    let output = markhor_cli(&args).await;

    assert!(output.status.success(), "{}", text(&output.stderr));
}

#[tokio::test]
async fn a_rebuild_derives_folds_cuts_forks_and_turn_refs_from_the_journal() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.track_native_turns();

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let expected = shown(&client, chat).await;

    rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(commands[1]),
        expected,
        None,
    )
    .await;

    let after = send_new(&client, chat, "after the cut").await;

    wait_status(&client, chat, after, CommandStatus::Completed).await;

    let expected = shown(&client, chat).await;

    rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(after),
        expected,
        None,
    )
    .await;
    fork(
        &client,
        chat,
        ConversationId::new_v7(),
        &block_id(commands[0]),
    )
    .await;

    let (other, others) = chat_with_turns(&client, 2).await;
    let id = CommandId::new_v7();
    let expected = shown(&client, other).await;

    rewind(&client, other, id, &block_id(others[1]), expected, None).await;
    undo(&client, other, &id.to_string()).await;
    server.stop();

    let before = state_of(&database(dir.path()));

    assert!(before.iter().all(|table| !table.is_empty()), "{before:?}");
    database(dir.path()).execute_batch(WIPE).unwrap();
    rebuild(dir.path()).await;

    assert_eq!(state_of(&database(dir.path())), before);
}
