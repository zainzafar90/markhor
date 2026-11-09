use markhor_contract::chat_settings::Subagents;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, ProjectId, WorktreeId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::write::{ConversationCreatedReply, ConversationMode, CreateConversation};
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::receipt::{parse_harness, parse_uuid};
use crate::conversation::acp::stored_acp_agent;
use crate::conversation::base_fetch;
use crate::conversation::create::{Stored, reply};
use crate::conversation::settings::{parse_subagents, requested_subagents};
use crate::handoff::key::AgentKey;
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

pub struct Existing {
    pub request_title: Option<String>,
    pub request_cwd: Option<String>,
    pub mode: ConversationMode,
    /* as created; later settings changes don't count */
    pub created_subagents: Subagents,
    pub stored: Stored,
}

/* worktree mode: a folder worktree exists */
pub fn find_existing(conn: &Connection, id: ConversationId) -> Result<Option<Existing>, OpError> {
    let row = conn
        .query_row(
            "SELECT c.request_title, c.request_cwd, c.title, c.cwd, c.default_model, c.harness,
                 c.project_id, c.worktree_id,
                 EXISTS (SELECT 1 FROM worktrees w WHERE w.conversation_id = c.conversation_id
                         AND w.kind = 'folder'),
                 c.subagents, c.acp_agent, c.account_id,
                 (SELECT json_extract(j.envelope, '$.data.subagents') FROM journal j
                  WHERE j.conversation_id = c.conversation_id AND j.type = 'conversation.created')
             FROM conversations c WHERE c.conversation_id = ?1",
            params![id.to_string()],
            |row| {
                Ok((
                    (
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ),
                    row.get::<_, String>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, bool>(8)?,
                    (row.get::<_, String>(9)?, row.get::<_, String>(12)?),
                    (
                        row.get::<_, Option<String>>(10)?,
                        row.get::<_, Option<String>>(11)?,
                    ),
                ))
            },
        )
        .optional()?;

    let Some((texts, harness, project_id, worktree_id, folder, subagents, (acp_agent, account))) =
        row
    else {
        return Ok(None);
    };

    let (request_title, request_cwd, title, cwd, default_model) = texts;

    let mode = if folder {
        ConversationMode::Worktree
    } else {
        ConversationMode::InFolder
    };

    let agent = AgentKey::from_columns(&harness, acp_agent, account)?;

    Ok(Some(Existing {
        request_title,
        request_cwd,
        mode,
        created_subagents: parse_subagents(&subagents.1)?,
        stored: Stored {
            title,
            cwd,
            default_model,
            harness: agent.harness,
            project_id: project_id
                .map(|id| parse_uuid(&id).map(ProjectId))
                .transpose()?,
            worktree_id: worktree_id
                .map(|id| parse_uuid(&id).map(WorktreeId))
                .transpose()?,
            subagents: parse_subagents(&subagents.0)?,
            acp_agent: agent.acp_agent,
            account_id: agent.account,
        },
    }))
}

/* same id: same body replays, else conflict */
pub fn replay(
    conn: &Connection,
    meta: EnvironmentMeta,
    body: &CreateConversation,
    harness: Harness,
) -> Result<Option<ConversationCreatedReply>, OpError> {
    let Some(existing) = find_existing(conn, body.conversation_id)? else {
        return Ok(None);
    };

    let (created_harness, created_acp): (String, Option<String>) = conn.query_row(
        "SELECT json_extract(envelope, '$.data.harness'),
                json_extract(envelope, '$.data.acp_agent') FROM journal
         WHERE conversation_id = ?1 AND type = 'conversation.created'",
        [body.conversation_id.to_string()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    let created_harness = parse_harness(&created_harness)?;

    let same = existing.request_title == body.title
        && existing.request_cwd == body.cwd
        && created_harness == body.harness.unwrap_or(harness)
        && acp_matches(stored_acp_agent(created_acp)?, body)
        && existing.stored.project_id == body.project_id
        && body.mode.is_none_or(|mode| existing.mode == mode)
        && crate::conversation::worktree_branch::matches_original(conn, body)?
        && existing.created_subagents == requested_subagents(body.subagents, created_harness);

    if !same {
        return Err(OpError::rejected(
            ErrorCode::ConversationIdConflict,
            "conversation_id was already used with a different body",
        ));
    }

    let mut replied = reply(meta, body.conversation_id, true, existing.stored);

    replied.base_fetch = base_fetch::load(conn, body.conversation_id)?;

    Ok(Some(replied))
}

/* a project chat may take its default agent */
fn acp_matches(
    created: Option<markhor_contract::acp_agent::AcpAgentId>,
    body: &CreateConversation,
) -> bool {
    let defaulted = body.acp_agent.is_none() && body.project_id.is_some() && created.is_some();

    defaulted || created == body.acp_agent
}

pub fn require_enabled(enabled: bool, harness: Harness) -> Result<(), OpError> {
    if enabled {
        return Ok(());
    }

    Err(OpError::rejected(
        ErrorCode::Unsupported,
        format!(
            "harness {} is not enabled on this server; nothing was stored",
            harness.as_str()
        ),
    ))
}

#[cfg(test)]
#[path = "conversation-replay-tests.rs"]
mod tests;
