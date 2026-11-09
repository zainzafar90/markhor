use std::path::Path;

use markhor_contract::chat_group::{CreateChatGroup, GroupPlacement};
use markhor_contract::command::{CommandKind, SubmitCommand};
use markhor_contract::event::{Event, TitleSource};
use markhor_contract::ids::ConversationId;
use markhor_contract::project::Project;
use markhor_contract::write::{ConversationMode, CreateConversation};
use rusqlite::{Connection, Transaction, params};

use crate::adapter_select::Adapters;
use crate::attachment::link::link_attachments;
use crate::chat_group::plan::PlannedTarget;
use crate::command::submit::accept;
use crate::command::text::text_command;
use crate::command::wake::Wake;
use crate::conversation::acp::acp_choice;
use crate::conversation::create::Stored;
use crate::conversation::existing::find_existing;
use crate::conversation::new_chat::{NewChat, insert, scratch_stored};
use crate::conversation::project::insert_project_chat;
use crate::conversation::settings::apply_settings;
use crate::conversation::title::titled_event;
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::scripts::process::ScriptJob;
use crate::store::open::EnvironmentMeta;
use crate::worktree::add::AddedWorktree;

pub struct StartContext<'a> {
    pub meta: EnvironmentMeta,
    pub adapters: &'a Adapters,
    pub body: &'a CreateChatGroup,
    pub project: Option<&'a Project>,
    pub data_dir: &'a Path,
}

pub struct Started {
    pub setup: Option<ScriptJob>,
    pub queued: bool,
}

pub fn create_body(body: &CreateChatGroup, planned: &PlannedTarget) -> CreateConversation {
    let mode = match body.placement {
        GroupPlacement::Worktree => ConversationMode::Worktree,
        GroupPlacement::InFolder => ConversationMode::InFolder,
    };

    CreateConversation {
        conversation_id: planned.target.conversation_id,
        title: None,
        cwd: None,
        harness: Some(planned.target.harness),
        project_id: body.project_id,
        mode: Some(mode),
        subagents: None,
        acp_agent: planned.target.acp_agent.clone(),
        base: None,
        reuse_worktree: None,
        branch: None,
    }
}

pub fn start_target(
    tx: &Transaction<'_>,
    cx: &StartContext<'_>,
    planned: &PlannedTarget,
    added: Option<AddedWorktree>,
) -> Result<Started, OpError> {
    let chat = planned.target.conversation_id;
    let mut setup = None;

    if find_existing(tx, chat)?.is_none() {
        setup = create_chat(tx, cx, planned, added)?;
    }

    if let Some(settings) = &planned.settings {
        apply_settings(tx, cx.meta, chat, settings)?;
    }

    retitle(tx, cx.meta, chat, &planned.title)?;

    let origin = cx.body.targets[0].conversation_id;

    if chat != origin && !cx.body.attachments.is_empty() {
        link_attachments(tx, &cx.body.attachments, origin, chat)?;
    }

    let command = SubmitCommand {
        attachments: cx.body.attachments.clone(),
        images_as_files: cx.body.images_as_files,
        retry_of: None,
        ..text_command(
            planned.target.command_id,
            CommandKind::QueueNext,
            cx.body.text.clone(),
        )
    };
    let accepted = accept(tx, cx.meta, cx.adapters, chat, &command)?;

    Ok(Started {
        setup,
        queued: matches!(accepted.wake, Wake::Schedule),
    })
}

fn create_chat(
    tx: &Connection,
    cx: &StartContext<'_>,
    planned: &PlannedTarget,
    added: Option<AddedWorktree>,
) -> Result<Option<ScriptJob>, OpError> {
    let create = create_body(cx.body, planned);
    let harness = planned.target.harness;
    let acp_agent = acp_choice(harness, planned.target.acp_agent.as_ref(), cx.adapters)?;
    let title = crate::conversation::input::validate_title(None)?;

    if let Some(project) = cx.project {
        let (_, setup) = insert_project_chat(
            tx,
            cx.meta,
            (&create, harness, acp_agent.clone()),
            title,
            project.clone(),
            added,
        )?;

        return Ok(setup);
    }

    let stored = scratch_stored(cx.data_dir, &NewChat::from(&create), title, harness)?;
    let stored = Stored {
        acp_agent,
        ..stored
    };

    insert(tx, cx.meta, &NewChat::from(&create), &stored, &now(tx)?)?;

    Ok(None)
}

/* only over the default title; a rename wins */
fn retitle(
    tx: &Connection,
    meta: EnvironmentMeta,
    chat: ConversationId,
    title: &str,
) -> Result<(), OpError> {
    let changed = tx.execute(
        "UPDATE conversations SET title = ?2, title_source = 'auto'
         WHERE conversation_id = ?1 AND title_source IS NULL",
        params![chat.to_string(), title],
    )?;

    if changed == 0 {
        return Ok(());
    }

    let event = Event::ConversationTitled {
        title: title.to_owned(),
        source: TitleSource::Auto,
    };

    append(tx, meta, &now(tx)?, titled_event(chat, event))?;

    Ok(())
}
