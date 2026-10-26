use std::path::Path;

use rusqlite::Connection;
use zenro_contract::agent_controls::PlanMode;
use zenro_contract::event::Event;
use zenro_contract::handoff::{AgentRef, ControlSet, PendingSwitch, SwitchKind};
use zenro_contract::ids::{ConversationId, TransferId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::transfer_inbox::BeginInbox;
use zenro_contract::transfer_link::MovedIn;
use zenro_contract::worktree::{WorktreeFacts, WorktreeKind};
use zenro_contract::write::CreateConversation;

use crate::conversation::controls::agent_controls;
use crate::conversation::create::{Stored, chat_event, insert, scratch_stored};
use crate::conversation::input::validate_title;
use crate::journal::append::append;
use crate::op_error::OpError;
use crate::project::row::live_project;
use crate::rebuild::state::set_controls;
use crate::store::open::EnvironmentMeta;
use crate::transfer::inbox::InboxFolder;
use crate::transfer::replay::apply_moved_in;
use crate::worktree::row::insert_worktree;

/* what one commit transaction works from */
pub struct Ctx<'a> {
    pub meta: EnvironmentMeta,
    pub tid: TransferId,
    pub chat: ConversationId,
    pub begin: &'a BeginInbox,
    pub folder: Option<&'a InboxFolder>,
    pub data_dir: &'a Path,
    pub at: String,
}

fn refuse(message: &str) -> OpError {
    OpError::rejected(ErrorCode::MoveRefused, message)
}

/* the chat row and its worktree, in the agent the source chat had */
pub fn create_chat(tx: &Connection, ctx: &Ctx<'_>) -> Result<(), OpError> {
    let facts = &ctx.begin.locked.facts;
    let settings = &facts.settings;
    let title = validate_title(Some(&facts.title))?;
    let controls = agent_controls(facts.harness);

    if !controls.modes.contains(&settings.permission_mode)
        || (settings.plan == PlanMode::On && !controls.plan)
    {
        return Err(refuse("The agent cannot run in this chat's mode there"));
    }

    let create = CreateConversation {
        conversation_id: ctx.chat,
        title: None,
        cwd: None,
        harness: Some(facts.harness),
        project_id: ctx.folder.map(|folder| folder.project_id),
        mode: None,
        subagents: Some(settings.subagents),
        acp_agent: facts.acp_agent.clone(),
    };
    let base = scratch_stored(ctx.data_dir, &create, title, facts.harness)?;
    let stored = match ctx.folder {
        Some(folder) => {
            live_project(tx, folder.project_id)?;

            Stored {
                cwd: folder.path.clone(),
                project_id: Some(folder.project_id),
                worktree_id: Some(folder.worktree_id),
                ..base
            }
        }
        None => base,
    };
    let stored = Stored {
        default_model: settings.model.clone(),
        acp_agent: facts.acp_agent.clone(),
        ..stored
    };

    insert(tx, ctx.meta, &create, &stored, &ctx.at)?;

    if let Some(folder) = ctx.folder {
        let worktree = WorktreeFacts {
            worktree_id: folder.worktree_id,
            project_id: folder.project_id,
            kind: WorktreeKind::Folder,
            path: folder.path.clone(),
            branch: folder.branch.clone(),
            base_branch: folder.base_branch.clone(),
            base_commit: folder.base_commit.clone(),
        };

        insert_worktree(tx, ctx.chat, &worktree, &ctx.at)?;
        append(
            tx,
            ctx.meta,
            &ctx.at,
            chat_event(ctx.chat, Event::WorktreeCreated(worktree)),
        )?;
    }

    set_controls(
        tx,
        ctx.chat,
        settings.permission_mode,
        settings.plan,
        &settings.effort,
    )?;
    append(
        tx,
        ctx.meta,
        &ctx.at,
        chat_event(
            ctx.chat,
            Event::ConversationSettingsChanged {
                subagents: settings.subagents,
                default_model: settings.model.clone(),
                permission_mode: settings.permission_mode,
                plan: settings.plan,
                effort: settings.effort.clone(),
            },
        ),
    )?;

    Ok(())
}

pub fn moved_pending(begin: &BeginInbox) -> PendingSwitch {
    let facts = &begin.locked.facts;

    PendingSwitch {
        from: AgentRef {
            harness: facts.harness,
            acp_agent: facts.acp_agent.clone(),
            /* a moved chat uses the Default account */
            account: None,
            model: facts.settings.model.clone(),
        },
        from_controls: ControlSet {
            permission_mode: facts.settings.permission_mode,
            plan: facts.settings.plan,
            effort: facts.settings.effort.clone(),
        },
        kind: SwitchKind::Moved,
        resumes: false,
        mode_note: None,
        moved_from: Some(begin.source_name.clone()),
    }
}

/* the chat's first turn on this machine starts fresh and carries the brief */
pub fn mark_moved_in(tx: &Connection, ctx: &Ctx<'_>, blocks: u64) -> Result<(), OpError> {
    let moved = MovedIn {
        transfer_id: ctx.tid,
        source_name: ctx.begin.source_name.clone(),
        source_conversation_id: ctx.begin.source_conversation_id,
        pending: moved_pending(ctx.begin),
        blocks,
    };

    apply_moved_in(tx, ctx.chat, &moved)?;
    append(
        tx,
        ctx.meta,
        &ctx.at,
        chat_event(ctx.chat, Event::ConversationMovedIn(moved)),
    )?;

    Ok(())
}
