use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::event::Event;
use markhor_contract::harness::Harness;
use markhor_contract::ids::WorktreeId;
use markhor_contract::project::Project;
use markhor_contract::worktree::{WorktreeFacts, WorktreeKind};
use markhor_contract::write::{ConversationCreatedReply, CreateConversation};
use rusqlite::Connection;

use crate::conversation::base_fetch;
use crate::conversation::create::{DEFAULT_MODEL, Stored, chat_event, reply};
use crate::conversation::new_chat::{NewChat, insert};
use crate::conversation::settings::requested_subagents;
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::project::defaults::chat_account;
use crate::scripts::process::ScriptJob;
use crate::scripts::start::begin_setup;
use crate::store::open::EnvironmentMeta;
use crate::worktree::add::AddedWorktree;
use crate::worktree::reuse::{claim_worktree, require_free};
use crate::worktree::row::insert_worktree;
use crate::worktree::setup_steps::save_copy;

/* rows and events for one project chat; */
/* never commits */
pub fn insert_project_chat(
    tx: &Connection,
    meta: EnvironmentMeta,
    (body, harness, acp_agent): (&CreateConversation, Harness, Option<AcpAgentId>),
    title: String,
    project: Project,
    added: Option<AddedWorktree>,
) -> Result<(ConversationCreatedReply, Option<ScriptJob>), OpError> {
    let at = now(tx)?;

    let reused = match body.reuse_worktree {
        Some(id) => Some(require_free(tx, id, project.project_id)?),
        None => None,
    };

    let fetch = added.as_ref().and_then(|added| added.fetch.clone());
    let copy = added.as_ref().and_then(|added| added.copy.clone());

    let facts = added.map(|added| WorktreeFacts {
        worktree_id: WorktreeId::new_v7(),
        project_id: project.project_id,
        kind: WorktreeKind::Folder,
        path: added.folder,
        branch: added.branch,
        base_branch: added.base_branch,
        base_commit: added.base_commit,
    });

    let cwd = match (&facts, &reused) {
        (Some(facts), _) => facts.path.clone(),
        (None, Some(old)) => old.path.clone(),
        (None, None) => project.path.clone(),
    };

    let mut stored = Stored {
        title,
        cwd,
        default_model: DEFAULT_MODEL.to_owned(),
        harness,
        project_id: Some(project.project_id),
        worktree_id: facts.as_ref().map(|facts| facts.worktree_id),
        subagents: requested_subagents(body.subagents, harness),
        acp_agent: acp_agent.clone(),
        account_id: chat_account(tx, &project, harness)?,
    };

    insert(tx, meta, &NewChat::from(body), &stored, &at)?;
    base_fetch::save(tx, body.conversation_id, fetch.as_ref())?;

    let mut setup = None;

    if let Some(facts) = facts {
        insert_worktree(tx, body.conversation_id, &facts, &at)?;

        append(
            tx,
            meta,
            &at,
            chat_event(body.conversation_id, Event::WorktreeCreated(facts)),
        )?;

        save_copy(tx, body.conversation_id, copy.as_ref())?;
        setup = begin_setup(tx, body.conversation_id)?;
    }

    if let Some(old) = &reused {
        let claimed = claim_worktree(tx, meta, old, body.conversation_id)?;

        stored.worktree_id = Some(claimed.worktree_id);
    }

    let mut reply = reply(meta, body.conversation_id, false, stored);

    reply.base_fetch = fetch;

    Ok((reply, setup))
}
