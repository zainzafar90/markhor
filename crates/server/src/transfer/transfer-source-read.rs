/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/http.ts */
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, TransferId};
use markhor_contract::transfer_steps::{ChatSettings, MAX_MOVED_BLOCKS};
use rusqlite::{Connection, OptionalExtension, params};

use crate::conversation::settings_stored::stored_settings;
use crate::handoff::key::AgentKey;
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::rewind::fork_copy::shown_blocks;
use crate::transfer::moves::{has_active_run, read_leaving};
use crate::transfer::refusal::refused;
use crate::transfer::source_blocks::{Window, window};
use crate::transfer::source_folder::Base;
use crate::transfer::source_manifest::{Manifest, read_manifest};
use crate::worktree::row::live_worktree_of;

pub struct ChatRead {
    pub title: String,
    pub cwd: String,
    pub harness: Harness,
    pub acp_agent: Option<AcpAgentId>,
    pub settings: ChatSettings,
    pub project_name: Option<String>,
    pub base: Option<Base>,
    pub turns: u64,
    pub window: Window,
    pub manifest: Manifest,
    pub running: bool,
    pub moving: bool,
}

/* `own`: transfer holding the lock, if any */
pub fn read_chat(
    conn: &Connection,
    chat: ConversationId,
    own: Option<TransferId>,
) -> Result<ChatRead, OpError> {
    let (title, cwd, harness, acp, project): (
        String,
        String,
        String,
        Option<String>,
        Option<String>,
    ) = conn
        .query_row(
            "SELECT c.title, c.cwd, c.harness, c.acp_agent, p.name FROM conversations c
             LEFT JOIN projects p ON p.project_id = c.project_id
             WHERE c.conversation_id = ?1",
            params![chat.to_string()],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .optional()?
        .ok_or_else(|| OpError::not_found("conversation not found"))?;

    let agent = AgentKey::from_columns(&harness, acp, None)?;
    let stored = stored_settings(conn, chat)?;

    let turns: i64 = conn.query_row(
        &format!(
            "SELECT COUNT(*) FROM blocks WHERE {} AND kind = 'user_text'",
            shown_blocks()
        ),
        params![chat.to_string(), i64::MAX],
        |row| row.get(0),
    )?;

    let window = window(conn, chat)?;

    if window.counted > MAX_MOVED_BLOCKS {
        return Err(refused(
            "This chat has over 10,000 blocks, which a move does not carry",
        ));
    }

    Ok(ChatRead {
        title,
        cwd,
        harness: agent.harness,
        acp_agent: agent.acp_agent,
        settings: ChatSettings {
            model: stored.current.default_model,
            effort: stored.current.effort,
            permission_mode: stored.current.permission_mode,
            plan: stored.current.plan,
            subagents: stored.current.subagents,
        },
        project_name: project,
        base: live_worktree_of(conn, chat)?.map(|worktree| Base {
            branch: worktree.base_branch,
            commit: worktree.base_commit,
        }),
        turns: to_u64(turns)?,
        window,
        manifest: read_manifest(conn, chat)?,
        running: has_active_run(conn, chat)?,
        moving: read_leaving(conn, chat)?.is_some_and(|link| Some(link.transfer_id) != own),
    })
}

#[cfg(test)]
#[path = "transfer-source-read-tests.rs"]
mod tests;
