use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::chat_group::GroupPlacement;
use markhor_contract::chat_settings::ChatSettings;
use markhor_contract::command::{CommandKind, SubmitCommand};
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::project::Project;
use rusqlite::Connection;

use crate::adapter_select::Adapters;
use crate::command::receipt::find_receipt;
use crate::command::text::text_command;
use crate::conversation::acp::acp_choice;
use crate::conversation::existing::find_existing;
use crate::mcp::child_mode::child_settings;
use crate::mcp::children::{MAX_CHILDREN_PER_DAY, chat_mode, made_today, started_by};
use crate::mcp::children_room::require_live_room;
use crate::mcp::sessions::McpScope;
use crate::op_error::OpError;
use crate::project::row::live_project;

pub struct Request {
    pub harness: Harness,
    pub acp_agent: Option<AcpAgentId>,
    pub model: Option<String>,
    pub effort: Option<String>,
    pub prompt: String,
    pub placement: GroupPlacement,
}

#[derive(Clone, Copy)]
pub struct Ids {
    pub chat: ConversationId,
    pub command: CommandId,
}

pub struct Fresh {
    pub project: Project,
    pub settings: Option<ChatSettings>,
}

pub enum Checked {
    Replay,
    Fresh(Box<Fresh>),
}

pub fn first_message(request: &Request, ids: Ids) -> SubmitCommand {
    text_command(ids.command, CommandKind::QueueNext, request.prompt.clone())
}

fn conflict() -> OpError {
    OpError::invalid("that key already made a different chat; use a new key")
}

/* reads only; the write rechecks */
pub fn check(
    conn: &Connection,
    adapters: &Adapters,
    scope: McpScope,
    request: &Request,
    ids: Ids,
    now: i64,
) -> Result<Checked, OpError> {
    let parent = scope.conversation_id;

    if started_by(conn, parent)?.is_some() {
        return Err(OpError::invalid(
            "a chat an agent started cannot start chats",
        ));
    }

    acp_choice(request.harness, request.acp_agent.as_ref(), adapters)?;

    if adapters.get(request.harness).is_none() {
        return Err(OpError::invalid(format!(
            "{} is not enabled on this server",
            request.harness.as_str()
        )));
    }

    if let Some(existing) = find_existing(conn, ids.chat)? {
        let stored = (existing.stored.harness, existing.stored.acp_agent);

        return replayed(conn, parent, request, ids, stored);
    }

    refuse_past_caps(conn, parent, now)?;

    let project = live_project(conn, scope.project_id)?;
    let settings = child_settings(
        request.harness,
        chat_mode(conn, parent)?,
        request.model.as_deref(),
        request.effort.as_deref(),
        request.placement,
    )?;

    Ok(Checked::Fresh(Box::new(Fresh { project, settings })))
}

fn replayed(
    conn: &Connection,
    parent: ConversationId,
    request: &Request,
    ids: Ids,
    (harness, acp_agent): (Harness, Option<AcpAgentId>),
) -> Result<Checked, OpError> {
    let same_parent = started_by(conn, ids.chat)? == Some(parent);
    let same_prompt = find_receipt(conn, ids.command)?.is_some_and(|receipt| {
        receipt.fingerprint == first_message(request, ids).fingerprint(ids.chat)
    });

    let same_agent = harness == request.harness && acp_agent == request.acp_agent;

    if same_parent && same_prompt && same_agent {
        return Ok(Checked::Replay);
    }

    Err(conflict())
}

fn refuse_past_caps(conn: &Connection, parent: ConversationId, now: i64) -> Result<(), OpError> {
    require_live_room(conn, parent)?;

    if made_today(conn, parent, "chat", now)? >= MAX_CHILDREN_PER_DAY {
        return Err(OpError::invalid(format!(
            "at most {MAX_CHILDREN_PER_DAY} new chats a day from one chat"
        )));
    }

    Ok(())
}

#[cfg(test)]
#[path = "mcp-create-acp-tests.rs"]
mod acp_tests;
