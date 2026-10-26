use std::{path::Path, str::FromStr, time::Duration};

use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
use uuid::Uuid;
use zenro_contract::ids::EnvironmentId;

use crate::op_error::OpError;
use crate::store::migrate::migrate;
use crate::store::schema::{APPROVALS_DDL, DDL, SCHEMA_VERSION, TITLES_DDL, search_ddl};
use crate::store::schema_attachments::ATTACHMENTS_DDL;
use crate::store::schema_bookmarks::BOOKMARKS_DDL;
use crate::store::schema_checkpoints::CHECKPOINTS_DDL;
use crate::store::schema_controls::CONTROLS_DDL;
use crate::store::schema_import::IMPORT_DDL;
use crate::store::schema_inputs::INPUTS_DDL;
use crate::store::schema_limits::LIMITS_DDL;
use crate::store::schema_marks::MARKS_DDL;
use crate::store::schema_merge_methods::MERGE_METHODS_DDL;
use crate::store::schema_pr_drafts::PR_DRAFTS_DDL;
use crate::store::schema_push::{PUSH_DDL, PUSH_OWNERS_DDL};
use crate::store::schema_rewind_settlement::REWIND_SETTLEMENT_DDL;
use crate::store::schema_rewinds::REWINDS_DDL;
use crate::store::schema_runs::{QUESTIONS_DDL, RECOVERY_DDL, RUNS_DDL};
use crate::store::schema_scripts::SCRIPTS_DDL;
use crate::store::schema_settings::{SETTINGS_DDL, SETTINGS_REVISION_DDL};
use crate::store::schema_shared::{SHARED_PROCESSES_DDL, STEER_RUN_DDL};
use crate::store::schema_stash::{STASH_DDL, STASH_RESTORES_DDL};
use crate::store::schema_turns::TURNS_DDL;
use crate::store::schema_usage::USAGE_DDL;
use crate::store::schema_warm::WARM_DDL;
use crate::store::schema_workspace::WORKSPACE_DDL;

pub const BUSY_TIMEOUT: Duration = Duration::from_secs(5);
pub const DATABASE_FILE: &str = "zenro.sqlite3";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnvironmentMeta {
    pub environment_id: EnvironmentId,
    pub journal_generation: u64,
}

/* inspect read-only before any write */
pub fn validate_existing(path: &Path) -> Result<(), OpError> {
    if !path.exists() {
        return Ok(());
    }

    let conn = Connection::open_with_flags(path, read_only_flags())?;
    conn.busy_timeout(BUSY_TIMEOUT)?;

    inspect(&conn).map(|_| ()).map_err(|error| match error {
        OpError::Persistence(detail) => {
            OpError::Persistence(format!("cannot inspect existing database: {detail}"))
        }
        rejected => rejected,
    })
}

pub fn open_writer(path: &Path) -> Result<(Connection, EnvironmentMeta), OpError> {
    let mut conn = Connection::open(path)?;
    conn.busy_timeout(BUSY_TIMEOUT)?;

    let mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |row| row.get(0))?;

    if !mode.eq_ignore_ascii_case("wal") {
        return Err(OpError::Persistence(format!(
            "journal_mode is {mode}, not wal"
        )));
    }

    conn.execute_batch("PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON;")?;

    let meta = initialize(&mut conn)?;

    Ok((conn, meta))
}

pub fn open_reader(path: &Path) -> Result<Connection, OpError> {
    let conn = Connection::open_with_flags(path, read_only_flags())?;
    conn.busy_timeout(BUSY_TIMEOUT)?;

    Ok(conn)
}

pub fn read_only_flags() -> OpenFlags {
    OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX
}

fn initialize(conn: &mut Connection) -> Result<EnvironmentMeta, OpError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

    let meta = match inspect(&tx)? {
        Some((meta, version)) => {
            migrate(&tx, version)?;

            meta
        }
        None => {
            let environment_id = EnvironmentId::new_v7();

            tx.execute_batch(DDL)?;
            tx.execute_batch(&search_ddl())?;
            tx.execute_batch(APPROVALS_DDL)?;
            tx.execute_batch(RUNS_DDL)?;
            tx.execute_batch(RECOVERY_DDL)?;
            tx.execute_batch(TITLES_DDL)?;
            tx.execute_batch(QUESTIONS_DDL)?;
            tx.execute_batch(WORKSPACE_DDL)?;
            tx.execute_batch(SETTINGS_DDL)?;
            tx.execute_batch(USAGE_DDL)?;
            tx.execute_batch(LIMITS_DDL)?;
            tx.execute_batch(SETTINGS_REVISION_DDL)?;
            tx.execute_batch(MARKS_DDL)?;
            tx.execute_batch(CONTROLS_DDL)?;
            tx.execute_batch(WARM_DDL)?;
            tx.execute_batch(PUSH_DDL)?;
            tx.execute_batch(PUSH_OWNERS_DDL)?;
            tx.execute_batch(SCRIPTS_DDL)?;
            tx.execute_batch(STASH_DDL)?;
            tx.execute_batch(STASH_RESTORES_DDL)?;
            tx.execute_batch(TURNS_DDL)?;
            tx.execute_batch(INPUTS_DDL)?;
            tx.execute_batch(IMPORT_DDL)?;
            tx.execute_batch(ATTACHMENTS_DDL)?;
            tx.execute_batch(STEER_RUN_DDL)?;
            tx.execute_batch(SHARED_PROCESSES_DDL)?;
            tx.execute_batch(BOOKMARKS_DDL)?;
            tx.execute_batch(CHECKPOINTS_DDL)?;
            for ddl in [
                MERGE_METHODS_DDL,
                REWINDS_DDL,
                REWIND_SETTLEMENT_DDL,
                PR_DRAFTS_DDL,
            ] {
                tx.execute_batch(ddl)?;
            }
            tx.execute(
                "INSERT INTO environment VALUES (1, ?1, 1, ?2)",
                params![environment_id.to_string(), SCHEMA_VERSION],
            )?;

            EnvironmentMeta {
                environment_id,
                journal_generation: 1,
            }
        }
    };

    tx.commit()?;

    Ok(meta)
}

/* None: empty file that may be initialized */
pub fn inspect(conn: &Connection) -> Result<Option<(EnvironmentMeta, i64)>, OpError> {
    let objects: i64 =
        conn.query_row("SELECT COUNT(*) FROM sqlite_schema", [], |row| row.get(0))?;
    let has_environment: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'environment')",
        [],
        |row| row.get(0),
    )?;

    if !has_environment {
        if objects == 0 {
            return Ok(None);
        }

        return Err(OpError::invalid(
            "not a zenro database; refusing to modify it",
        ));
    }

    let row: Option<(String, i64, i64)> = conn
        .query_row(
            "SELECT environment_id, journal_generation, schema_version FROM environment",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;

    let Some((id, generation, version)) = row else {
        return Err(OpError::invalid(
            "environment row missing; refusing to modify",
        ));
    };

    if !(1..=SCHEMA_VERSION).contains(&version) {
        return Err(OpError::invalid(format!(
            "unsupported schema version {version}; this build supports 1 to {SCHEMA_VERSION}"
        )));
    }

    let environment_id = Uuid::from_str(&id)
        .map(EnvironmentId)
        .map_err(|error| OpError::invalid(format!("stored environment_id is invalid: {error}")))?;

    let meta = EnvironmentMeta {
        environment_id,
        journal_generation: u64::try_from(generation)
            .map_err(|_| OpError::invalid("stored journal_generation is negative"))?,
    };

    Ok(Some((meta, version)))
}
