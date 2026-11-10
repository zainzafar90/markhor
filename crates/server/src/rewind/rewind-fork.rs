use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::rewind::{ForkReply, ForkRequest, Forked};
use markhor_contract::session_cut::StoredCut;
use rusqlite::{Connection, params};

use crate::conversation::create::{Stored, chat_event, reply};
use crate::conversation::existing::find_existing;
use crate::conversation::new_chat::{NewChat, insert};
use crate::conversation::settings_stored::stored_settings;
use crate::handoff::rewind_fork::{fork_agent, set_controls};
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::rewind::cut::write_cut;
use crate::rewind::fork_copy::{Copied, copy_blocks};
use crate::rewind::fork_cut::{Source, fork_cut, read_source};
use crate::rewind::fork_replay::earlier_fork;
use crate::rewind::service::Rewinds;
use crate::rewind::turns::{refuse_if_running, require_fork_turn, turn_at};
use crate::store::open::EnvironmentMeta;

/* one copy write shared by fork and rebuild */
pub fn apply_forked(
    conn: &Connection,
    new_chat: ConversationId,
    forked: &Forked,
    at: &str,
) -> Result<Copied, OpError> {
    let copied = copy_blocks(
        conn,
        forked.source_conversation_id,
        new_chat,
        forked.up_to_ordinal,
        &forked.source_title,
    )?;

    write_cut(conn, new_chat, forked.cut.as_ref())?;
    conn.execute(
        "INSERT INTO forks (conversation_id, source_conversation_id, source_run_id, forked_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            new_chat.to_string(),
            forked.source_conversation_id.to_string(),
            forked.source_run_id.to_string(),
            at
        ],
    )?;

    Ok(copied)
}

pub async fn fork(
    rewinds: &Rewinds,
    chat: ConversationId,
    request: ForkRequest,
) -> Result<ForkReply, OpError> {
    let meta = rewinds.store.meta();
    let new_chat = request.conversation_id;

    if let Some(done) = earlier_fork(rewinds, chat, new_chat).await? {
        return Ok(done);
    }

    let _hold = rewinds.hold(chat).await?;
    let probe = request.clone();
    let source = rewinds
        .store
        .read(move |conn| read_source(conn, chat, &probe))
        .await?;
    let _folder = rewinds
        .folders
        .acquire_for_queue(
            &source.facts.cwd,
            std::time::Duration::from_secs(30),
            || OpError::rejected(ErrorCode::GitBusy, "another operation holds this folder"),
        )
        .await?;

    if !std::path::Path::new(&source.facts.cwd).is_dir() {
        return Err(OpError::not_found("the source folder is gone"));
    }

    let cut = fork_cut(rewinds, &source).await?;

    rewinds
        .store
        .write(move |tx| create_fork(tx, meta, chat, new_chat, &source, cut))
        .await
}

fn create_fork(
    tx: &rusqlite::Transaction<'_>,
    meta: EnvironmentMeta,
    chat: ConversationId,
    new_chat: ConversationId,
    source: &Source,
    cut: StoredCut,
) -> Result<ForkReply, OpError> {
    refuse_if_running(tx, chat)?;
    require_fork_turn(tx, &turn_at(tx, chat, &source.facts.turn.block_id)?)?;

    let at = now(tx)?;
    let mut stored = fork_stored(tx, chat)?;
    let carried = match &source.agent {
        Some(agent) => Some(fork_agent(tx, chat, &mut stored, agent)?),
        None => None,
    };
    let create = NewChat::with_id(new_chat);

    insert(tx, meta, &create, &stored, &at)?;
    copy_controls(tx, chat, new_chat)?;

    if let Some(controls) = &carried {
        set_controls(tx, new_chat, controls)?;
    }

    journal_inherited(tx, meta, new_chat, &at)?;

    let mut forked = Forked {
        source_conversation_id: chat,
        source_title: source.title.clone(),
        source_run_id: source.facts.turn.run_id,
        up_to_ordinal: source.up_to,
        copied: 0,
        truncated: false,
        cut: Some(cut),
    };
    let copied = apply_forked(tx, new_chat, &forked, &at)?;

    forked.copied = copied.copied;
    forked.truncated = copied.truncated;

    append(
        tx,
        meta,
        &at,
        chat_event(new_chat, Event::ConversationForked(forked.clone())),
    )?;

    Ok(ForkReply {
        environment_id: meta.environment_id,
        replayed: false,
        created: reply(meta, new_chat, false, stored),
        source_conversation_id: chat,
        copied: forked.copied,
        truncated: forked.truncated,
    })
}

/* rebuild reads the inherited controls from this */
fn journal_inherited(
    conn: &Connection,
    meta: EnvironmentMeta,
    new_chat: ConversationId,
    at: &str,
) -> Result<(), OpError> {
    let current = stored_settings(conn, new_chat)?.current;
    let event = Event::ConversationSettingsChanged {
        subagents: current.subagents,
        default_model: current.default_model,
        permission_mode: current.permission_mode,
        plan: current.plan,
        effort: current.effort,
        agent_options: current.agent_options,
    };

    append(conn, meta, at, chat_event(new_chat, event)).map(|_| ())
}

/* same folder, project, agent, model; own title */
fn fork_stored(conn: &Connection, chat: ConversationId) -> Result<Stored, OpError> {
    let existing =
        find_existing(conn, chat)?.ok_or_else(|| OpError::not_found("conversation not found"))?;
    let mut stored = existing.stored;

    stored.title = format!("{} (fork)", stored.title);
    stored.worktree_id = None;

    Ok(stored)
}

fn copy_controls(
    conn: &Connection,
    chat: ConversationId,
    new_chat: ConversationId,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE conversations SET (permission_mode, plan, effort, agent_options) =
             (SELECT permission_mode, plan, effort, agent_options FROM conversations
              WHERE conversation_id = ?1)
         WHERE conversation_id = ?2",
        params![chat.to_string(), new_chat.to_string()],
    )?;

    Ok(())
}
