use markhor_contract::handoff::{Handoff, HandoffFacts};
use markhor_contract::ids::{BlobId, BlockId};
use markhor_contract::reply::ErrorCode;
use rusqlite::Connection;

use crate::account::store::find;
use crate::handoff::brief::{Brief, Built};
use crate::handoff::build::{Prepared, prepare};
use crate::handoff::git_note::git_note;
use crate::handoff::record::{divider_id, journal_handoff, read_brief, store_brief, stored_facts};
use crate::history::block_write::block_exists;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::store::handle::Store;

pub const TOO_LONG_TEXT: &str = "This chat's last message is too long to hand over; trim it first";

const BRIEF_END: &str = "--- End of the earlier conversation. The request starts below. ---";

pub fn compose(brief: &str, text: &str) -> String {
    format!("{brief}\n\n{BRIEF_END}\n\n{text}")
}

pub fn home_dir() -> Result<String, OpError> {
    std::env::var("HOME")
        .map_err(|_| OpError::Persistence("the server's home folder is not known".to_owned()))
}

fn facts(
    prepared: &Prepared,
    brief: Option<(&Brief, BlobId)>,
    account: Option<String>,
) -> HandoffFacts {
    let agent = prepared.agent.agent_ref();

    HandoffFacts {
        agent: agent.harness,
        acp_agent: agent.acp_agent,
        model: agent.model,
        account,
        switch_kind: prepared.pending.switch.kind,
        brief_tokens: brief.as_ref().map(|(brief, _)| brief.tokens),
        brief_blob_id: brief.map(|(_, blob)| blob),
        mode_note: prepared.pending.switch.mode_note.clone(),
        moved_from: prepared.pending.switch.moved_from.clone(),
    }
}

/* removed account keeps its label for old dividers */
fn account_label(conn: &Connection, prepared: &Prepared) -> Result<Option<String>, OpError> {
    let Some(id) = prepared.agent.key.account else {
        return Ok(None);
    };

    Ok(find(conn, id)?.map(|row| row.label))
}

/* a restart after a lost resume writes a second divider */
fn free_divider_id(conn: &Connection, scope: &RunScope) -> Result<BlockId, OpError> {
    let first = divider_id(scope);

    if !block_exists(conn, &first)? {
        return Ok(first);
    }

    Ok(BlockId(format!("{}:fresh", first.0)))
}

/* a failed first attempt keeps its divider */
fn resend(
    conn: &Connection,
    scope: &RunScope,
    divider: &str,
    text: &str,
) -> Result<String, OpError> {
    let stored = stored_facts(conn, scope.conversation_id, divider)?;

    match stored.and_then(|facts| facts.brief_blob_id) {
        Some(blob) => Ok(compose(&read_brief(conn, &blob)?, text)),
        None => Ok(text.to_owned()),
    }
}

/* first-turn transaction: divider, brief, text to send */
pub fn with_brief(
    conn: &Connection,
    scope: &RunScope,
    text: &str,
    context: (&str, Option<&str>),
) -> Result<String, OpError> {
    let Some(prepared) = prepare(conn, scope.conversation_id, Some(scope.command_id), context)?
    else {
        return Ok(text.to_owned());
    };

    if let Some(divider) = &prepared.pending.divider {
        return resend(conn, scope, divider, text);
    }

    let brief = match &prepared.built {
        Built::TooLong => {
            return Err(OpError::rejected(ErrorCode::HandoffTooLong, TOO_LONG_TEXT));
        }
        Built::Nothing => None,
        Built::Brief(brief) => Some(brief.clone()),
    };
    let stored = brief
        .as_ref()
        .map(|brief| store_brief(conn, scope.conversation_id, &brief.text))
        .transpose()?;
    let handoff = Handoff {
        block_id: free_divider_id(conn, scope)?,
        facts: facts(
            &prepared,
            brief.as_ref().zip(stored),
            account_label(conn, &prepared)?,
        ),
    };

    journal_handoff(conn, scope, &now(conn)?, handoff)?;

    Ok(brief.map_or_else(|| text.to_owned(), |brief| compose(&brief.text, text)))
}

pub async fn prepare_text(store: &Store, scope: RunScope, text: String) -> Result<String, OpError> {
    let home = home_dir()?;
    let git = git_note(store, scope.conversation_id).await?;

    store
        .write(move |tx| with_brief(tx, &scope, &text, (&home, git.as_deref())))
        .await
}
