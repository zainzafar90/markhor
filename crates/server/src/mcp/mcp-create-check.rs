use rusqlite::Connection;
use zenro_contract::agent_controls::PermissionMode;
use zenro_contract::chat_group::GroupPlacement;
use zenro_contract::chat_settings::ChatSettings;
use zenro_contract::command::{CommandKind, CommandSettings, SubmitCommand};
use zenro_contract::harness::Harness;
use zenro_contract::ids::{CommandId, ConversationId};
use zenro_contract::project::Project;

use crate::adapter_select::Adapters;
use crate::command::receipt::find_receipt;
use crate::conversation::controls::parse_mode;
use crate::conversation::existing::find_existing;
use crate::mcp::child_mode::child_settings;
use crate::mcp::children::{
    MAX_CHILDREN_PER_DAY, MAX_LIVE_CHILDREN, MAX_LIVE_CHILDREN_PER_SERVER, live_children,
    live_children_on_server, made_today, started_by,
};
use crate::mcp::sessions::McpScope;
use crate::op_error::OpError;
use crate::project::row::live_project;

pub struct Request {
    pub harness: Harness,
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
    /* the same key and request: the chat already exists */
    Replay,
    Fresh(Box<Fresh>),
}

pub fn first_message(request: &Request, ids: Ids) -> SubmitCommand {
    SubmitCommand {
        command_id: ids.command,
        kind: CommandKind::QueueNext,
        text: request.prompt.clone(),
        settings: CommandSettings::default(),
        expected_run_id: None,
        expected_environment_id: None,
        attachments: Vec::new(),
        images_as_files: false,
    }
}

fn parent_mode(conn: &Connection, parent: ConversationId) -> Result<PermissionMode, OpError> {
    let text: String = conn.query_row(
        "SELECT permission_mode FROM conversations WHERE conversation_id = ?1",
        [parent.to_string()],
        |row| row.get(0),
    )?;

    parse_mode(&text)
}

fn conflict() -> OpError {
    OpError::invalid("that key already made a different chat; use a new key")
}

/* reads only: the same rules run again inside the write */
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

    if adapters.get(request.harness).is_none() {
        return Err(OpError::invalid(format!(
            "{} is not enabled on this server",
            request.harness.as_str()
        )));
    }

    if let Some(existing) = find_existing(conn, ids.chat)? {
        return replayed(conn, parent, request, ids, existing.stored.harness);
    }

    refuse_past_caps(conn, parent, now)?;

    let project = live_project(conn, scope.project_id)?;
    let settings = child_settings(
        request.harness,
        parent_mode(conn, parent)?,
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
    harness: Harness,
) -> Result<Checked, OpError> {
    let same_parent = started_by(conn, ids.chat)? == Some(parent);
    let same_prompt = find_receipt(conn, ids.command)?.is_some_and(|receipt| {
        receipt.fingerprint == first_message(request, ids).fingerprint(ids.chat)
    });

    if same_parent && same_prompt && harness == request.harness {
        return Ok(Checked::Replay);
    }

    Err(conflict())
}

fn refuse_past_caps(conn: &Connection, parent: ConversationId, now: i64) -> Result<(), OpError> {
    if live_children(conn, parent)? >= MAX_LIVE_CHILDREN {
        return Err(OpError::invalid(format!(
            "at most {MAX_LIVE_CHILDREN} chats you started can be live; wait for one to finish"
        )));
    }

    if made_today(conn, parent, "chat", now)? >= MAX_CHILDREN_PER_DAY {
        return Err(OpError::invalid(format!(
            "at most {MAX_CHILDREN_PER_DAY} new chats a day from one chat"
        )));
    }

    if live_children_on_server(conn)? >= MAX_LIVE_CHILDREN_PER_SERVER {
        return Err(OpError::invalid(format!(
            "this server already runs {MAX_LIVE_CHILDREN_PER_SERVER} agent-made chats"
        )));
    }

    Ok(())
}
