#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::reconcile::{ReconcileOutcome, RecoveryNote};
use markhor_server::SCHEMA_VERSION;

use support::flow::{create_conversation, page};
use support::recovery::{crash_and_reconcile, database};
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

/* v5 to v7 only added these */
const BACK_TO_V4: &str = "
DROP TABLE questions;
ALTER TABLE conversations DROP COLUMN title_source;
ALTER TABLE blocks DROP COLUMN recovery_outcome;
ALTER TABLE blocks DROP COLUMN recovery_evidence;
UPDATE environment SET schema_version = 4;
";

#[tokio::test]
async fn a_v4_database_backfills_recovery_notes_from_the_journal() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let conversation = create_conversation(&server.client()).await;
    let server = crash_and_reconcile(server, adapter.clone(), conversation, "not_started").await;

    server.stop();
    let old_database = database(dir.path());

    undo_to(&old_database, 7);
    old_database.execute_batch(BACK_TO_V4).unwrap();
    drop(old_database);

    let server = TestServer::start(dir.path(), adapter);
    let blocks = page(&server.client(), conversation).await.blocks;
    let notes: Vec<_> = blocks
        .iter()
        .filter_map(|block| match &block.kind {
            BlockKind::UserText {
                status, recovery, ..
            } => Some((*status, recovery.clone())),
            _ => None,
        })
        .collect();

    assert_eq!(
        notes,
        vec![(
            CommandStatus::Failed,
            Some(RecoveryNote {
                outcome: ReconcileOutcome::NotStarted,
                evidence: "fake history says not_started".to_owned(),
            })
        )]
    );

    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(version, SCHEMA_VERSION);
}
