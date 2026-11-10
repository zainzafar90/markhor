use markhor_contract::chat_settings::{ChatSettings, ChatSettingsReply, Subagents};
use markhor_contract::event::Event;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use rusqlite::{Connection, params};

use crate::conversation::controls::check_controls;
use crate::conversation::create::chat_event;
use crate::conversation::settings_options::options_column;
use crate::conversation::settings_stored::{Stored, stored_settings};
use crate::conversation::settings_values::{
    Requested, SettingValues, conflicting, merged, requested, values_at,
};
use crate::handoff::chosen::note_chosen;
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;
use crate::transfer::moves::refuse_if_leaving;

const MAX_MODEL_LEN: usize = 128;

/* the journal is the revision's source of truth */
pub const SETTINGS_REVISION: &str = "(SELECT COALESCE(MAX(j.seq), 0) FROM journal j
    WHERE j.type = 'conversation.settings_changed' AND j.conversation_id = c.conversation_id)";

/* Codex off until measured; pi, ACP have none */
pub fn default_subagents(harness: Harness) -> Subagents {
    match harness {
        Harness::Codex | Harness::Pi | Harness::Cursor | Harness::Acp => Subagents::Off,
        Harness::Claude | Harness::Opencode | Harness::Fake => Subagents::On,
    }
}

pub fn requested_subagents(requested: Option<Subagents>, harness: Harness) -> Subagents {
    requested.unwrap_or(default_subagents(harness))
}

pub fn parse_subagents(text: &str) -> Result<Subagents, OpError> {
    match text {
        "on" => Ok(Subagents::On),
        "off" => Ok(Subagents::Off),
        other => Err(OpError::Persistence(format!(
            "stored subagents {other} is unknown"
        ))),
    }
}

/* an argv value: no leading dash */
pub fn valid_model_name(name: &str) -> Result<String, OpError> {
    let allowed = |c: char| c.is_ascii_alphanumeric() || "._:/@[]-".contains(c);
    let valid = !name.is_empty()
        && name.len() <= MAX_MODEL_LEN
        && !name.starts_with('-')
        && name.chars().all(allowed);

    if !valid {
        return Err(OpError::invalid(format!(
            "a model must be 1 to {MAX_MODEL_LEN} of A-Z a-z 0-9 . _ : / @ [ ] -, not starting with -"
        )));
    }

    Ok(name.to_owned())
}

/* matching values replay even from stale revisions */
fn check_revision(
    conn: &Connection,
    id: ConversationId,
    expected: Option<u64>,
    stored: &Stored,
    next: &SettingValues,
) -> Result<(), OpError> {
    let Some(expected) = expected.filter(|expected| *expected != stored.revision) else {
        return Ok(());
    };

    let then = values_at(conn, id, expected)?;

    if then.is_some_and(|then| !conflicting(&then, &stored.current, next)) {
        return Ok(());
    }

    Err(OpError::rejected(
        ErrorCode::SettingsConflict,
        format!(
            "settings changed since revision {expected}; now at {}",
            stored.revision
        ),
    ))
}

fn save(conn: &Connection, id: ConversationId, next: &SettingValues) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET subagents = ?2, default_model = ?3,
             permission_mode = ?4, plan = ?5, effort = ?6, agent_options = ?7
         WHERE conversation_id = ?1",
        params![
            id.to_string(),
            next.subagents.as_str(),
            next.default_model,
            next.permission_mode.as_str(),
            next.plan.as_str(),
            next.effort,
            options_column(next.agent_options)?,
        ],
    )?;

    Ok(())
}

/* the same values again journal nothing */
pub async fn change_settings(
    store: &Store,
    conversation_id: ConversationId,
    body: ChatSettings,
) -> Result<ChatSettingsReply, OpError> {
    let meta = store.meta();

    store
        .write(move |tx| {
            refuse_if_leaving(tx, conversation_id)?;

            apply_settings(tx, meta, conversation_id, &body)
        })
        .await
}

/* in the caller's transaction; never commits */
pub fn apply_settings(
    tx: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    body: &ChatSettings,
) -> Result<ChatSettingsReply, OpError> {
    apply_requested(
        tx,
        meta,
        conversation_id,
        requested(body)?,
        body.expected_settings_revision,
    )
}

/* in the caller's transaction; never commits */
pub fn apply_requested(
    tx: &Connection,
    meta: EnvironmentMeta,
    conversation_id: ConversationId,
    wanted: Requested,
    expected_revision: Option<u64>,
) -> Result<ChatSettingsReply, OpError> {
    let stored = stored_settings(tx, conversation_id)?;
    let next = merged(&stored.current, &wanted);
    let replayed = stored.current == next;
    let mut revision = stored.revision;

    if !replayed {
        check_controls(stored.harness, next.permission_mode, next.plan)?;
        check_revision(tx, conversation_id, expected_revision, &stored, &next)?;
        note_chosen(tx, conversation_id, next.permission_mode, next.plan)?;
        save(tx, conversation_id, &next)?;

        let event = Event::ConversationSettingsChanged {
            subagents: next.subagents,
            default_model: next.default_model.clone(),
            permission_mode: next.permission_mode,
            plan: next.plan,
            effort: next.effort.clone(),
            agent_options: next.agent_options,
        };

        revision = append(tx, meta, &now(tx)?, chat_event(conversation_id, event))?.seq;
    }

    Ok(ChatSettingsReply {
        environment_id: meta.environment_id,
        replayed,
        conversation_id,
        subagents: next.subagents,
        default_model: next.default_model,
        permission_mode: next.permission_mode,
        plan: next.plan,
        effort: next.effort,
        agent_options: next.agent_options,
        settings_revision: revision,
        uncached_reread: !replayed && stored.started,
    })
}
