//! Opening guard. An existing file is validated through a READ-ONLY
//! connection (no pragmas, no DDL) before anything writes to it, so an older
//! binary never mutates a newer, foreign or other-environment database.

use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};

use super::schema::{DDL, SCHEMA_VERSION};
use crate::model::IntakeError;

/// Read-only validation of a pre-existing file; a missing file is fine.
pub fn validate_existing(path: &Path, environment_id: &str) -> Result<(), IntakeError> {
    if !path.exists() {
        return Ok(());
    }
    // READ_ONLY: a writable handle would roll back a hot journal while
    // merely inspecting, mutating a file we may then refuse. A read-only
    // handle reports that case as an error instead. Any failure here is a
    // refusal; there is deliberately no writable retry.
    let inspected = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(IntakeError::from)
    .and_then(|conn| {
        conn.busy_timeout(Duration::from_secs(10))?;
        check(&conn, environment_id)
    });
    match inspected {
        Ok(_) => Ok(()),
        Err(IntakeError::Persistence(detail)) => Err(IntakeError::Invalid(format!(
            "cannot safely inspect existing database read-only ({detail}); \
             refusing to open it (recover it with the tool that owns it first)"
        ))),
        Err(other) => Err(other),
    }
}

/// Creates the schema and environment row atomically if absent. Re-checks
/// under the write lock because another opener may have raced us.
pub fn initialize(conn: &mut Connection, environment_id: &str) -> Result<(), IntakeError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if !check(&tx, environment_id)? {
        tx.execute_batch(DDL)?;
        tx.execute(
            "INSERT INTO environment VALUES (1, ?1, 1, ?2)",
            params![environment_id, SCHEMA_VERSION],
        )?;
    }
    tx.commit()?;
    Ok(())
}

/// `Ok(true)` when this is our supported, matching database; `Ok(false)`
/// when the file is empty and may be initialized; otherwise a refusal.
fn check(conn: &Connection, environment_id: &str) -> Result<bool, IntakeError> {
    let objects: i64 = conn.query_row("SELECT COUNT(*) FROM sqlite_schema", [], |r| r.get(0))?;
    let has_environment: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'environment')",
        [],
        |r| r.get(0),
    )?;
    if !has_environment {
        return if objects == 0 {
            Ok(false)
        } else {
            Err(IntakeError::Invalid(
                "not a zenro intake database; refusing to modify it".into(),
            ))
        };
    }
    let meta: Option<(String, i64)> = conn
        .query_row(
            "SELECT environment_id, schema_version FROM environment",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    // Initialization is atomic, so a table without its row is not ours.
    let (id, version) = meta.ok_or_else(|| {
        IntakeError::Invalid("environment metadata missing; refusing to modify".into())
    })?;
    if version != SCHEMA_VERSION {
        return Err(IntakeError::Invalid(format!(
            "unsupported schema version {version} (this build supports {SCHEMA_VERSION})"
        )));
    }
    if id != environment_id {
        return Err(IntakeError::Invalid(format!(
            "database belongs to environment {id}"
        )));
    }
    Ok(true)
}
