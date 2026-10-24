//! SQLite-backed authority. Every operation opens its own connection so
//! concurrent callers contend on real SQLite locks, as separate API workers
//! would; short `BEGIN IMMEDIATE` transactions serialize writers.

mod accept;
mod init;
mod projection;
mod read;
mod schema;

use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::model::{
    Accepted, Defaults, EnvironmentInfo, IntakeError, QueueEntry, QueueView, Receipt,
};
use crate::submit::Submission;
pub use projection::{CatchUp, RebuildReason};

#[derive(Clone, Debug)]
pub struct Store {
    path: PathBuf,
    /// What projection recovery did when this handle was opened.
    pub opened_with: CatchUp,
}

impl Store {
    /// Opens or creates the environment database. A foreign, newer-schema or
    /// other-environment file is refused before any write touches it.
    pub fn open(path: &Path, environment_id: &str) -> Result<Self, IntakeError> {
        init::validate_existing(path, environment_id)?;
        let mut conn = connect(path)?;
        init::initialize(&mut conn, environment_id)?;
        let opened_with = projection::catch_up(&mut conn)?;
        Ok(Self {
            path: path.to_path_buf(),
            opened_with,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn create_conversation(
        &self,
        conversation_id: &str,
        defaults: &Defaults,
    ) -> Result<(), IntakeError> {
        let conn = connect(&self.path)?;
        conn.execute(
            "INSERT INTO conversations (conversation_id, harness, model, permission_policy_ref, workspace)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                conversation_id,
                defaults.harness,
                defaults.model,
                defaults.permission_policy_ref,
                defaults.workspace
            ],
        )?;
        Ok(())
    }

    /// Conditional settings mutation: unlike queue-next appends, this does
    /// require the caller to have observed the current settings revision.
    pub fn update_defaults(
        &self,
        conversation_id: &str,
        expected_settings_revision: i64,
        defaults: &Defaults,
    ) -> Result<i64, IntakeError> {
        let mut conn = connect(&self.path)?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current: i64 = tx
            .query_row(
                "SELECT settings_revision FROM conversations WHERE conversation_id = ?1",
                [conversation_id],
                |r| r.get(0),
            )
            .optional()?
            .ok_or(IntakeError::UnknownConversation)?;
        if current != expected_settings_revision {
            return Err(IntakeError::RevisionConflict { current });
        }
        tx.execute(
            "UPDATE conversations SET harness = ?2, model = ?3, permission_policy_ref = ?4,
             workspace = ?5, settings_revision = settings_revision + 1 WHERE conversation_id = ?1",
            params![
                conversation_id,
                defaults.harness,
                defaults.model,
                defaults.permission_policy_ref,
                defaults.workspace
            ],
        )?;
        tx.commit()?;
        Ok(current + 1)
    }

    /// Durably accepts one command for `origin_device`, the authenticated
    /// principal. Returns only after COMMIT succeeded.
    pub fn accept(
        &self,
        conversation_id: &str,
        origin_device: &str,
        submission: &Submission,
    ) -> Result<Accepted, IntakeError> {
        let mut conn = connect(&self.path)?;
        accept::accept(&mut conn, conversation_id, origin_device, submission)
    }

    /// Stored receipt plus current mutable status, for lost-response recovery.
    pub fn command(&self, command_id: &str) -> Result<Accepted, IntakeError> {
        let conn = connect(&self.path)?;
        let receipt = read::receipt(&conn, command_id)?.ok_or(IntakeError::UnknownCommand)?;
        let status = read::status(&conn, command_id)?;
        Ok(Accepted {
            receipt,
            status,
            replayed: true,
            environment_id: read::environment_id(&conn)?,
        })
    }

    /// Read identity a client binds its submissions to.
    pub fn environment(&self) -> Result<EnvironmentInfo, IntakeError> {
        let conn = connect(&self.path)?;
        Ok(EnvironmentInfo {
            environment_id: read::environment_id(&conn)?,
            journal_generation: read::generation(&conn)?,
        })
    }

    pub fn receipts(&self, conversation_id: &str) -> Result<Vec<Receipt>, IntakeError> {
        read::receipts(&connect(&self.path)?, conversation_id)
    }

    pub fn conversation_revision(&self, conversation_id: &str) -> Result<i64, IntakeError> {
        read::revision(&connect(&self.path)?, conversation_id)
    }

    /// Reads the materialized queue projection in one consistent snapshot.
    pub fn queue_view(&self, conversation_id: &str) -> Result<QueueView, IntakeError> {
        let mut conn = connect(&self.path)?;
        let tx = conn.transaction()?;
        read::revision(&tx, conversation_id)?;
        projection::read_view(&tx, conversation_id)
    }

    /// Folds the journal from scratch without touching the projection; the
    /// reference that a rebuilt projection must equal.
    pub fn fold_queue_from_journal(
        &self,
        conversation_id: &str,
    ) -> Result<Vec<QueueEntry>, IntakeError> {
        projection::fold(&connect(&self.path)?, conversation_id)
    }

    pub fn catch_up_projection(&self) -> Result<CatchUp, IntakeError> {
        projection::catch_up(&mut connect(&self.path)?)
    }
}

fn connect(path: &Path) -> Result<Connection, IntakeError> {
    let conn = Connection::open(path)?;
    conn.busy_timeout(Duration::from_secs(10))?;
    let mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
    if !mode.eq_ignore_ascii_case("wal") {
        return Err(IntakeError::Persistence(format!(
            "journal_mode {mode}, expected wal"
        )));
    }
    // FULL: an acknowledged acceptance survives power loss, not only a crash.
    conn.execute_batch("PRAGMA synchronous = FULL; PRAGMA foreign_keys = ON;")?;
    Ok(conn)
}
