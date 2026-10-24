//! The acceptance transaction (PROTOCOL §9): resolve idempotency, validate
//! the observed revision, freeze effective settings, assign queue order,
//! append the journal event, update the projection, then commit.

use rusqlite::{Connection, TransactionBehavior, params};

use super::{projection, read};
use crate::model::{Accepted, IntakeError, Receipt, Snapshot};
use crate::submit::{CommandKind, Submission};

pub const ACCEPTED_EVENT: &str = "command.accepted";

pub fn accept(
    conn: &mut Connection,
    conversation_id: &str,
    origin_device: &str,
    submission: &Submission,
) -> Result<Accepted, IntakeError> {
    submission.validate(conversation_id)?;
    let fingerprint = submission.fingerprint(conversation_id);

    // IMMEDIATE takes the write lock before the lookup, so two concurrent
    // first submissions of one ID cannot both observe "absent".
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // Environment precondition first, inside the write lock: an intent bound
    // to another environment is neither replayed nor appended here.
    let environment_id = read::environment_id(&tx)?;
    if let Some(expected) = &submission.expected_environment_id
        && *expected != environment_id
    {
        return Err(IntakeError::EnvironmentMismatch {
            actual: environment_id,
        });
    }
    if let Some(receipt) = read::receipt(&tx, &submission.command_id)? {
        // Identity resolves before kind and revision checks. IDs are
        // environment-local for one owner: the authenticated device is origin
        // metadata, so an identical intent from another device replays the
        // receipt with the first origin, while any changed intent conflicts.
        if receipt.fingerprint != fingerprint {
            return Err(IntakeError::IdConflict);
        }
        let status = read::status(&tx, &receipt.command_id)?;
        return Ok(Accepted {
            receipt,
            status,
            replayed: true,
            environment_id,
        });
    }
    if submission.kind != CommandKind::QueueNext {
        // Steer/interrupt need an exact active run and a capability-proven
        // adapter; neither exists yet. Never degrade them into a queued turn.
        return Err(IntakeError::Unsupported(format!(
            "{} is not supported by this build; nothing was queued",
            submission.kind.as_str()
        )));
    }

    let (revision, position, snapshot) = tx
        .query_row(
            "SELECT revision, next_queue_position, harness, model, permission_policy_ref,
                    workspace, settings_revision
             FROM conversations WHERE conversation_id = ?1",
            [conversation_id],
            |r| {
                let overrides = &submission.settings;
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    Snapshot {
                        harness: r.get(2)?,
                        model: overrides.model.clone().map_or_else(|| r.get(3), Ok)?,
                        permission_policy_ref: overrides
                            .permission_policy_ref
                            .clone()
                            .map_or_else(|| r.get(4), Ok)?,
                        workspace: r.get(5)?,
                        settings_revision: r.get(6)?,
                    },
                ))
            },
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => IntakeError::UnknownConversation,
            other => other.into(),
        })?;

    // Queue-next is an append: an older observed revision is normal when two
    // devices race, so only a revision the server never reached is rejected.
    if let Some(expected) = submission.expected_conversation_revision
        && expected > revision
    {
        return Err(IntakeError::ResyncRequired { current: revision });
    }

    let generation = read::generation(&tx)?;
    let resulting_revision = revision + 1;
    let payload = serde_json::json!({
        "command_id": submission.command_id,
        "kind": submission.kind.as_str(),
        "queue_position": position,
        "resulting_revision": resulting_revision,
        "fingerprint": fingerprint,
        "origin_device": origin_device,
        "snapshot": snapshot,
    });
    tx.execute(
        "INSERT INTO events (journal_generation, schema_version, conversation_id, event_type,
                             causal_command_id, payload)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            generation,
            super::schema::SCHEMA_VERSION,
            conversation_id,
            ACCEPTED_EVENT,
            submission.command_id,
            payload.to_string()
        ],
    )?;
    let event_seq = tx.last_insert_rowid();
    let accepted_at: String = tx.query_row(
        "SELECT committed_at FROM events WHERE event_seq = ?1",
        [event_seq],
        |r| r.get(0),
    )?;

    let receipt = Receipt {
        command_id: submission.command_id.clone(),
        conversation_id: conversation_id.to_owned(),
        kind: submission.kind.as_str().to_owned(),
        fingerprint,
        origin_device: origin_device.to_owned(),
        acceptance_state: "accepted".into(),
        queue_position: position,
        journal_generation: generation,
        event_seq,
        resulting_revision,
        accepted_at,
        snapshot,
    };
    insert_receipt(&tx, &receipt, submission)?;
    tx.execute(
        "INSERT INTO queue_items (command_id, conversation_id, position, status)
         VALUES (?1, ?2, ?3, 'queued')",
        params![receipt.command_id, conversation_id, position],
    )?;
    tx.execute(
        "UPDATE conversations SET revision = ?2, next_queue_position = ?3 WHERE conversation_id = ?1",
        params![conversation_id, resulting_revision, position + 1],
    )?;
    projection::apply_accepted(&tx, conversation_id, &receipt)?;
    projection::advance_watermark(&tx, generation, event_seq)?;
    tx.commit()?;
    Ok(Accepted {
        receipt,
        status: "queued".into(),
        replayed: false,
        environment_id,
    })
}

fn insert_receipt(
    conn: &Connection,
    r: &Receipt,
    submission: &Submission,
) -> Result<(), IntakeError> {
    let overrides = serde_json::to_string(&submission.settings)
        .map_err(|e| IntakeError::Invalid(e.to_string()))?;
    conn.execute(
        "INSERT INTO commands (command_id, conversation_id, kind, fingerprint, submitted_text,
            submitted_overrides, origin_device, acceptance_state, queue_position,
            journal_generation, event_seq, resulting_revision, accepted_at, snap_harness,
            snap_model, snap_permission_policy_ref, snap_workspace, snap_settings_revision)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
        params![
            r.command_id,
            r.conversation_id,
            r.kind,
            r.fingerprint,
            submission.text,
            overrides,
            r.origin_device,
            r.acceptance_state,
            r.queue_position,
            r.journal_generation,
            r.event_seq,
            r.resulting_revision,
            r.accepted_at,
            r.snapshot.harness,
            r.snapshot.model,
            r.snapshot.permission_policy_ref,
            r.snapshot.workspace,
            r.snapshot.settings_revision
        ],
    )?;
    Ok(())
}
