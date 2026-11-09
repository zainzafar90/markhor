use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::migrate_v22_on::STEPS_FROM_V22;
use crate::store::schema::{
    APPROVALS_DDL, SCHEMA_VERSION, TITLES_DDL, search_backfill, search_ddl,
};
use crate::store::schema_attachments::{ATTACHMENTS_DDL, allow_steer_statuses};
use crate::store::schema_controls::{CONTROLS_DDL, controls_backfill};
use crate::store::schema_harness::allow_pi_harness;
use crate::store::schema_import::IMPORT_DDL;
use crate::store::schema_inputs::INPUTS_DDL;
use crate::store::schema_limits::{LIMITS_DDL, MODEL_SETTING_JOURNAL};
use crate::store::schema_marks::{MARKS_BACKFILL, MARKS_DDL};
use crate::store::schema_push::PUSH_DDL;
use crate::store::schema_runs::{QUESTIONS_DDL, RECOVERY_DDL, RUNS_DDL};
use crate::store::schema_scripts::SCRIPTS_DDL;
use crate::store::schema_settings::{SETTINGS_DDL, SETTINGS_JOURNAL, SETTINGS_REVISION_DDL};
use crate::store::schema_stash::STASH_DDL;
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

/* (version it reaches, step taking stored version) */
pub type Step = fn(&Connection, i64) -> Result<(), OpError>;

const STEPS_TO_V22: &[(i64, Step)] = &[
    (2, |conn, _| {
        conn.execute_batch(V1_CONVERSATIONS)?;
        conn.execute_batch(V1_JOURNAL)?;
        conn.execute_batch(&search_ddl())?;
        conn.execute_batch(&search_backfill())?;
        Ok(())
    }),
    (3, |conn, _| Ok(conn.execute_batch(APPROVALS_DDL)?)),
    (4, |conn, _| Ok(conn.execute_batch(RUNS_DDL)?)),
    (5, |conn, _| Ok(conn.execute_batch(RECOVERY_DDL)?)),
    (6, |conn, _| Ok(conn.execute_batch(TITLES_DDL)?)),
    (7, |conn, _| Ok(conn.execute_batch(QUESTIONS_DDL)?)),
    (8, |conn, _| {
        allow_projectless_journal(conn)?;
        conn.execute_batch(WORKSPACE_DDL)?;
        Ok(())
    }),
    (9, |conn, _| {
        conn.execute_batch(SETTINGS_DDL)?;
        conn.execute_batch(SETTINGS_JOURNAL)?;
        conn.execute_batch(USAGE_DDL)?;
        conn.execute_batch(USAGE_JOURNAL)?;
        Ok(())
    }),
    (10, |conn, _| allow_pi_harness(conn)),
    (11, |conn, _| {
        conn.execute_batch(LIMITS_DDL)?;
        conn.execute_batch(MODEL_SETTING_JOURNAL)?;
        Ok(())
    }),
    (12, |conn, _| Ok(conn.execute_batch(SETTINGS_REVISION_DDL)?)),
    (13, |conn, _| {
        conn.execute_batch(MARKS_DDL)?;
        conn.execute_batch(MARKS_BACKFILL)?;
        Ok(())
    }),
    (14, |conn, _| {
        conn.execute_batch(CONTROLS_DDL)?;
        conn.execute_batch(&controls_backfill())?;
        Ok(())
    }),
    (15, |conn, _| Ok(conn.execute_batch(WARM_DDL)?)),
    (16, |conn, _| Ok(conn.execute_batch(PUSH_DDL)?)),
    (17, |conn, _| Ok(conn.execute_batch(SCRIPTS_DDL)?)),
    (18, |conn, _| Ok(conn.execute_batch(STASH_DDL)?)),
    (19, |conn, _| Ok(conn.execute_batch(TURNS_DDL)?)),
    (20, |conn, _| Ok(conn.execute_batch(INPUTS_DDL)?)),
    (21, |conn, _| Ok(conn.execute_batch(IMPORT_DDL)?)),
    (22, |conn, _| {
        allow_steer_statuses(conn)?;
        conn.execute_batch(ATTACHMENTS_DDL)?;
        Ok(())
    }),
];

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

    for (version, step) in STEPS_TO_V22.iter().chain(STEPS_FROM_V22) {
        if *version > from {
            step(conn, from)?;
        }
    }

    conn.execute(
        "UPDATE environment SET schema_version = ?1",
        [SCHEMA_VERSION],
    )?;

    tracing::info!(from, to = SCHEMA_VERSION, "migrated database schema");

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_rise_by_one_and_end_at_the_schema_version() {
        let versions: Vec<i64> = STEPS_TO_V22
            .iter()
            .chain(STEPS_FROM_V22)
            .map(|(version, _)| *version)
            .collect();

        assert_eq!(versions, (2..=SCHEMA_VERSION).collect::<Vec<_>>());
    }
}
