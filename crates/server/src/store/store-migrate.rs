use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema::{
    APPROVALS_DDL, SCHEMA_VERSION, TITLES_DDL, search_backfill, search_ddl,
};
use crate::store::schema_attachments::{ATTACHMENTS_DDL, allow_steer_statuses};
use crate::store::schema_bookmarks::BOOKMARKS_DDL;
use crate::store::schema_checkpoints::CHECKPOINTS_DDL;
use crate::store::schema_controls::{CONTROLS_DDL, controls_backfill};
use crate::store::schema_harness::allow_pi_harness;
use crate::store::schema_import::IMPORT_DDL;
use crate::store::schema_inputs::INPUTS_DDL;
use crate::store::schema_limits::{LIMITS_DDL, MODEL_SETTING_JOURNAL};
use crate::store::schema_marks::{MARKS_BACKFILL, MARKS_DDL};
use crate::store::schema_merge_methods::MERGE_METHODS_DDL;
use crate::store::schema_push::{PUSH_DDL, PUSH_OWNERS_DDL};
use crate::store::schema_runs::{QUESTIONS_DDL, RECOVERY_DDL, RUNS_DDL};
use crate::store::schema_scripts::SCRIPTS_DDL;
use crate::store::schema_settings::{SETTINGS_DDL, SETTINGS_JOURNAL, SETTINGS_REVISION_DDL};
use crate::store::schema_shared::{SHARED_PROCESSES_DDL, STEER_RUN_DDL};
use crate::store::schema_stash::{STASH_DDL, STASH_RESTORES_DDL};
use crate::store::schema_turns::TURNS_DDL;
use crate::store::schema_usage::{USAGE_DDL, USAGE_JOURNAL};
use crate::store::schema_warm::WARM_DDL;
use crate::store::schema_workspace::{WORKSPACE_DDL, allow_projectless_journal};

const V1_CONVERSATIONS: &str = "
ALTER TABLE conversations ADD COLUMN harness TEXT NOT NULL DEFAULT 'claude'
    CHECK (harness IN ('claude', 'codex', 'opencode', 'fake'));
ALTER TABLE conversations ADD COLUMN resume_session_id TEXT;

UPDATE conversations SET harness = COALESCE(
    (SELECT r.harness FROM receipts r WHERE r.conversation_id = conversations.conversation_id
     ORDER BY r.seq DESC LIMIT 1),
    'claude');
UPDATE conversations SET resume_session_id =
    (SELECT json_extract(j.envelope, '$.data.native_session_id') FROM journal j
     WHERE j.conversation_id = conversations.conversation_id AND j.type = 'run.started'
     ORDER BY j.seq DESC LIMIT 1);

ALTER TABLE conversations DROP COLUMN session_started;
";

/* keeps every stored event parseable as v2 */
const V1_JOURNAL: &str = "
DROP TRIGGER journal_no_update;

UPDATE journal SET envelope = json_set(envelope, '$.data.harness',
    (SELECT c.harness FROM conversations c WHERE c.conversation_id = journal.conversation_id))
WHERE type = 'conversation.created';

CREATE TRIGGER journal_no_update BEFORE UPDATE ON journal
BEGIN SELECT RAISE(ABORT, 'journal is append-only'); END;
";

/* runs inside the caller's open transaction */
pub fn migrate(conn: &Connection, from: i64) -> Result<(), OpError> {
    if from == SCHEMA_VERSION {
        return Ok(());
    }

    if !(1..SCHEMA_VERSION).contains(&from) {
        return Err(OpError::invalid(format!(
            "cannot migrate schema version {from}; this build supports 1 to {SCHEMA_VERSION}"
        )));
    }

    if from == 1 {
        conn.execute_batch(V1_CONVERSATIONS)?;
        conn.execute_batch(V1_JOURNAL)?;
        conn.execute_batch(&search_ddl())?;
        conn.execute_batch(&search_backfill())?;
    }

    if from <= 2 {
        conn.execute_batch(APPROVALS_DDL)?;
    }

    if from <= 3 {
        conn.execute_batch(RUNS_DDL)?;
    }

    if from <= 4 {
        conn.execute_batch(RECOVERY_DDL)?;
    }

    if from <= 5 {
        conn.execute_batch(TITLES_DDL)?;
    }

    if from <= 6 {
        conn.execute_batch(QUESTIONS_DDL)?;
    }

    if from <= 7 {
        allow_projectless_journal(conn)?;
        conn.execute_batch(WORKSPACE_DDL)?;
    }

    if from <= 8 {
        conn.execute_batch(SETTINGS_DDL)?;
        conn.execute_batch(SETTINGS_JOURNAL)?;
        conn.execute_batch(USAGE_DDL)?;
        conn.execute_batch(USAGE_JOURNAL)?;
    }

    if from <= 9 {
        allow_pi_harness(conn)?;
    }

    if from <= 10 {
        conn.execute_batch(LIMITS_DDL)?;
        conn.execute_batch(MODEL_SETTING_JOURNAL)?;
    }

    if from <= 11 {
        conn.execute_batch(SETTINGS_REVISION_DDL)?;
    }

    if from <= 12 {
        conn.execute_batch(MARKS_DDL)?;
        conn.execute_batch(MARKS_BACKFILL)?;
    }

    if from <= 13 {
        conn.execute_batch(CONTROLS_DDL)?;
        conn.execute_batch(&controls_backfill())?;
    }

    if from <= 14 {
        conn.execute_batch(WARM_DDL)?;
    }

    if from <= 15 {
        conn.execute_batch(PUSH_DDL)?;
    }

    if from <= 16 {
        conn.execute_batch(SCRIPTS_DDL)?;
    }

    if from <= 17 {
        conn.execute_batch(STASH_DDL)?;
    }

    if from <= 18 {
        conn.execute_batch(TURNS_DDL)?;
    }

    if from <= 19 {
        conn.execute_batch(INPUTS_DDL)?;
    }

    if from <= 20 {
        conn.execute_batch(IMPORT_DDL)?;
    }

    if from <= 21 {
        allow_steer_statuses(conn)?;
        conn.execute_batch(ATTACHMENTS_DDL)?;
    }

    if from <= 22 {
        conn.execute_batch(PUSH_OWNERS_DDL)?;
    }

    if from <= 23 {
        conn.execute_batch(STASH_RESTORES_DDL)?;
    }

    if from <= 24 {
        conn.execute_batch(BOOKMARKS_DDL)?;
    }

    if from <= 25 {
        conn.execute_batch(STEER_RUN_DDL)?;
        conn.execute_batch(SHARED_PROCESSES_DDL)?;
    }

    if from <= 26 {
        conn.execute_batch(CHECKPOINTS_DDL)?;
    }

    if from <= 27 {
        conn.execute_batch(MERGE_METHODS_DDL)?;
    }

    conn.execute(
        "UPDATE environment SET schema_version = ?1",
        [SCHEMA_VERSION],
    )?;

    tracing::info!(from, to = SCHEMA_VERSION, "migrated database schema");

    Ok(())
}
