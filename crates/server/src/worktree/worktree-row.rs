use markhor_contract::event::Event;
use markhor_contract::ids::{ConversationId, ProjectId, WorktreeId};
use markhor_contract::worktree::{Worktree, WorktreeFacts, WorktreeState, WorktreeStateChange};
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::command::receipt::parse_uuid;
use crate::journal::append::{NewEvent, append, now, to_i64, to_u64};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;
use crate::worktree::text::{kind_text, parse_kind, parse_state, state_text};

pub const WORKTREE_COLUMNS: &str = "worktree_id, project_id, conversation_id, kind, path, branch,
    base_branch, base_commit, state, pr_url, pr_number, created_at";

pub struct RawWorktree {
    id: String,
    project: String,
    conversation: String,
    kind: String,
    path: String,
    branch: String,
    base_branch: String,
    base_commit: String,
    state: String,
    pr_url: Option<String>,
    pr_number: Option<i64>,
    created_at: String,
}

pub fn worktree_from_row(row: &Row<'_>) -> rusqlite::Result<RawWorktree> {
    Ok(RawWorktree {
        id: row.get(0)?,
        project: row.get(1)?,
        conversation: row.get(2)?,
        kind: row.get(3)?,
        path: row.get(4)?,
        branch: row.get(5)?,
        base_branch: row.get(6)?,
        base_commit: row.get(7)?,
        state: row.get(8)?,
        pr_url: row.get(9)?,
        pr_number: row.get(10)?,
        created_at: row.get(11)?,
    })
}

pub fn parse_worktree(raw: RawWorktree) -> Result<Worktree, OpError> {
    Ok(Worktree {
        worktree_id: WorktreeId(parse_uuid(&raw.id)?),
        project_id: ProjectId(parse_uuid(&raw.project)?),
        conversation_id: ConversationId(parse_uuid(&raw.conversation)?),
        kind: parse_kind(&raw.kind)?,
        path: raw.path,
        branch: raw.branch,
        base_branch: raw.base_branch,
        base_commit: raw.base_commit,
        state: parse_state(&raw.state)?,
        pr_url: raw.pr_url,
        pr_number: raw.pr_number.map(to_u64).transpose()?,
        created_at: raw.created_at,
    })
}

pub fn select_worktrees(
    conn: &Connection,
    filter: &str,
    value: &str,
) -> Result<Vec<Worktree>, OpError> {
    let sql = format!(
        "SELECT {WORKTREE_COLUMNS} FROM worktrees WHERE {filter} ORDER BY created_at DESC, worktree_id DESC"
    );

    let mut statement = conn.prepare_cached(&sql)?;
    let rows = statement.query_map(params![value], worktree_from_row)?;

    rows.map(|row| parse_worktree(row?)).collect()
}

pub fn find_worktree(conn: &Connection, id: WorktreeId) -> Result<Option<Worktree>, OpError> {
    let sql = format!("SELECT {WORKTREE_COLUMNS} FROM worktrees WHERE worktree_id = ?1");

    let row = conn
        .query_row(&sql, params![id.to_string()], worktree_from_row)
        .optional()?;

    row.map(parse_worktree).transpose()
}

/* the chat's one live worktree, if any */
pub fn live_worktree_of(
    conn: &Connection,
    id: ConversationId,
) -> Result<Option<Worktree>, OpError> {
    let found = select_worktrees(
        conn,
        "conversation_id = ?1 AND state <> 'removed'",
        &id.to_string(),
    )?;

    Ok(found.into_iter().next())
}

pub fn insert_worktree(
    conn: &Connection,
    conversation_id: ConversationId,
    facts: &WorktreeFacts,
    at: &str,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO worktrees (worktree_id, project_id, conversation_id, kind, path, branch,
             base_branch, base_commit, state, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'active', ?9)",
        params![
            facts.worktree_id.to_string(),
            facts.project_id.to_string(),
            conversation_id.to_string(),
            kind_text(facts.kind),
            facts.path,
            facts.branch,
            facts.base_branch,
            facts.base_commit,
            at,
        ],
    )?;

    conn.execute(
        "UPDATE conversations SET worktree_id = ?2 WHERE conversation_id = ?1",
        params![conversation_id.to_string(), facts.worktree_id.to_string()],
    )?;

    Ok(())
}

pub fn store_state(conn: &Connection, id: WorktreeId, state: WorktreeState) -> Result<(), OpError> {
    conn.execute(
        "UPDATE worktrees SET state = ?2 WHERE worktree_id = ?1",
        params![id.to_string(), state_text(state)],
    )?;

    Ok(())
}

pub fn store_pr(
    conn: &Connection,
    id: WorktreeId,
    pr_url: Option<&str>,
    pr_number: Option<u64>,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE worktrees SET pr_url = ?2, pr_number = ?3 WHERE worktree_id = ?1",
        params![id.to_string(), pr_url, pr_number.map(to_i64).transpose()?],
    )?;

    Ok(())
}

/* journals only a real change; never commits */
pub fn change_state(
    conn: &Connection,
    meta: EnvironmentMeta,
    worktree: &Worktree,
    state: WorktreeState,
) -> Result<bool, OpError> {
    let current = find_worktree(conn, worktree.worktree_id)?.map(|row| row.state);

    if current == Some(state) || current.is_none() || current == Some(WorktreeState::Removed) {
        return Ok(false);
    }

    store_state(conn, worktree.worktree_id, state)?;

    let event = NewEvent {
        conversation_id: worktree.conversation_id,
        run_id: None,
        command_id: None,
        event: Event::WorktreeStateChanged(WorktreeStateChange {
            worktree_id: worktree.worktree_id,
            state,
        }),
    };

    append(conn, meta, &now(conn)?, event)?;

    Ok(true)
}
