use std::path::Path;

use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::chat_settings::Subagents;
use markhor_contract::event::{CreatedFacts, Event};
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, NativeSessionId};
use markhor_contract::write::CreateConversation;
use rusqlite::{Connection, params};

use crate::conversation::controls::agent_controls;
use crate::conversation::create::{DEFAULT_MODEL, Stored, chat_event};
use crate::conversation::input::resolve_cwd;
use crate::conversation::settings::requested_subagents;
use crate::journal::append::append;
use crate::op_error::OpError;
use crate::project::chat::touch_project;
use crate::store::open::EnvironmentMeta;

/* create request fields the row keeps */
pub struct NewChat {
    pub conversation_id: ConversationId,
    pub title: Option<String>,
    pub cwd: Option<String>,
    pub subagents: Option<Subagents>,
}

impl NewChat {
    pub fn with_id(conversation_id: ConversationId) -> Self {
        Self {
            conversation_id,
            title: None,
            cwd: None,
            subagents: None,
        }
    }
}

impl From<&CreateConversation> for NewChat {
    fn from(body: &CreateConversation) -> Self {
        Self {
            conversation_id: body.conversation_id,
            title: body.title.clone(),
            cwd: body.cwd.clone(),
            subagents: body.subagents,
        }
    }
}

pub fn scratch_stored(
    data_dir: &Path,
    chat: &NewChat,
    title: String,
    harness: Harness,
) -> Result<Stored, OpError> {
    let scratch = data_dir
        .join("scratch")
        .join(chat.conversation_id.to_string());

    Ok(Stored {
        cwd: resolve_cwd(chat.cwd.as_deref(), &scratch)?,
        title,
        default_model: DEFAULT_MODEL.to_owned(),
        harness,
        project_id: None,
        worktree_id: None,
        subagents: requested_subagents(chat.subagents, harness),
        acp_agent: None,
        account_id: None,
    })
}

/* the row and conversation.created; never commits */
pub fn insert(
    conn: &Connection,
    meta: EnvironmentMeta,
    chat: &NewChat,
    stored: &Stored,
    at: &str,
) -> Result<(), OpError> {
    let native_session_id = NativeSessionId(uuid::Uuid::now_v7().to_string());

    conn.execute(
        "INSERT INTO conversations (conversation_id, title, cwd, default_model, request_title,
             request_cwd, native_session_id, last_activity_at, harness, project_id, subagents,
             permission_mode, acp_agent, account_id)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            chat.conversation_id.to_string(),
            stored.title,
            stored.cwd,
            stored.default_model,
            chat.title,
            chat.cwd,
            native_session_id.0,
            at,
            stored.harness.as_str(),
            stored.project_id.map(|id| id.to_string()),
            stored.subagents.as_str(),
            agent_controls(stored.harness).native_mode.as_str(),
            stored.acp_agent.as_ref().map(AcpAgentId::as_str),
            stored.account_id.map(|id| id.to_string()),
        ],
    )?;

    let event = Event::ConversationCreated(CreatedFacts {
        title: stored.title.clone(),
        default_model: stored.default_model.clone(),
        cwd: stored.cwd.clone(),
        harness: stored.harness,
        project_id: stored.project_id,
        subagents: stored.subagents,
        acp_agent: stored.acp_agent.clone(),
        account_id: stored.account_id,
    });

    append(conn, meta, at, chat_event(chat.conversation_id, event))?;
    touch_project(conn, chat.conversation_id, at)
}
