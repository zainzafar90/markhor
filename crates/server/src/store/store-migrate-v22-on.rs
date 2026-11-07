use rusqlite::Connection;

use crate::op_error::OpError;
use crate::store::schema_abandoned::ABANDONED_DDL;
use crate::store::schema_accounts::ACCOUNTS_DDL;
use crate::store::schema_agent_mcp::AGENT_MCP_DDL;
use crate::store::schema_approval_session::allow_approval_session;
use crate::store::schema_bookmarks::BOOKMARKS_DDL;
use crate::store::schema_checkpoint_recovery::CHECKPOINT_RECOVERY_DDL;
use crate::store::schema_checkpoint_safety::CHECKPOINT_SAFETY_DDL;
use crate::store::schema_checkpoints::CHECKPOINTS_DDL;
use crate::store::schema_fence::FENCE_DDL;
use crate::store::schema_groups::GROUPS_DDL;
use crate::store::schema_handoff::{HANDOFF_BACKFILL, HANDOFF_DDL};
use crate::store::schema_harness::{allow_acp_harness, allow_cursor_harness};
use crate::store::schema_merge_methods::MERGE_METHODS_DDL;
use crate::store::schema_pr_draft_revision::PR_DRAFT_REVISION_DDL;
use crate::store::schema_pr_drafts::PR_DRAFTS_DDL;
use crate::store::schema_push::PUSH_OWNERS_DDL;
use crate::store::schema_rewind_settlement::REWIND_SETTLEMENT_DDL;
use crate::store::schema_rewinds::REWINDS_DDL;
use crate::store::schema_run_ends::RUN_ENDS_DDL;
use crate::store::schema_schedule::SCHEDULE_DDL;
use crate::store::schema_schedule_operation::SCHEDULE_OPERATION_DDL;
use crate::store::schema_session_grant::add_session_grant;
use crate::store::schema_shared::{SHARED_PROCESSES_DDL, STEER_RUN_DDL};
use crate::store::schema_mcp_index::MCP_INDEX_DDL;
use crate::store::schema_shared_owner::SHARED_OWNER_DDL;
use crate::store::schema_stash::STASH_RESTORES_DDL;
use crate::store::schema_terminal::TERMINAL_GROUPS_DDL;
use crate::store::schema_tool_facts::add_tool_facts;
use crate::store::schema_transfer::TRANSFER_DDL;
use crate::store::schema_turns::TURNS_COVERING_DDL;
use crate::store::schema_worktree_moves::WORKTREE_MOVES_DDL;
use crate::store::schema_worktree_settings::WORKTREE_SETTINGS_DDL;

/* runs inside the caller's open transaction */
pub fn migrate_from_v22(conn: &Connection, from: i64) -> Result<(), OpError> {
    if from <= 22 {
        conn.execute_batch(PUSH_OWNERS_DDL)?;
    }

    if from <= 23 {
        conn.execute_batch(STASH_RESTORES_DDL)?;
    }

    if from <= 24 {
        conn.execute_batch(BOOKMARKS_DDL)?;
    }

    if from <= 25 {
        conn.execute_batch(STEER_RUN_DDL)?;
        conn.execute_batch(SHARED_PROCESSES_DDL)?;
    }

    if from <= 26 {
        conn.execute_batch(CHECKPOINTS_DDL)?;
    }

    if from <= 27 {
        conn.execute_batch(MERGE_METHODS_DDL)?;
    }

    if from <= 28 {
        conn.execute_batch(REWINDS_DDL)?;
    }

    if (27..=29).contains(&from) {
        conn.execute_batch(CHECKPOINT_SAFETY_DDL)?;
    }

    if from <= 30 {
        conn.execute_batch(CHECKPOINT_RECOVERY_DDL)?;
    }

    if from <= 31 {
        conn.execute_batch(REWIND_SETTLEMENT_DDL)?;
    }

    if from <= 32 {
        conn.execute_batch(PR_DRAFTS_DDL)?;
    }

    if from <= 33 {
        conn.execute_batch(SCHEDULE_DDL)?;
    }

    if from <= 34 {
        conn.execute_batch(TERMINAL_GROUPS_DDL)?;
    }

    if from <= 35 {
        conn.execute_batch(GROUPS_DDL)?;
    }

    if from <= 36 {
        conn.execute_batch(AGENT_MCP_DDL)?;
    }

    if from <= 37 {
        allow_acp_harness(conn)?;
    }

    if from <= 38 {
        conn.execute_batch(HANDOFF_DDL)?;
        conn.execute_batch(HANDOFF_BACKFILL)?;
    }

    if from <= 39 {
        conn.execute_batch(ACCOUNTS_DDL)?;
    }

    if from <= 40 {
        conn.execute_batch(TRANSFER_DDL)?;
    }

    if from <= 41 {
        conn.execute_batch(SCHEDULE_OPERATION_DDL)?;
        conn.execute_batch(PR_DRAFT_REVISION_DDL)?;
    }

    if from <= 42 {
        conn.execute_batch(SHARED_OWNER_DDL)?;
        conn.execute_batch(FENCE_DDL)?;
    }

    if from <= 43 {
        conn.execute_batch(TURNS_COVERING_DDL)?;
    }

    if from <= 44 {
        conn.execute_batch(WORKTREE_SETTINGS_DDL)?;
    }

    if from <= 45 {
        conn.execute_batch(WORKTREE_MOVES_DDL)?;
    }

    if from <= 46 {
        conn.execute_batch(RUN_ENDS_DDL)?;
    }

    if from <= 47 {
        conn.execute_batch(ABANDONED_DDL)?;
    }

    if from <= 48 {
        allow_cursor_harness(conn)?;
    }

    if from <= 49 {
        allow_approval_session(conn)?;
    }

    if from <= 50 {
        add_tool_facts(conn)?;
    }

    if from <= 51 {
        add_session_grant(conn)?;
    }

    if from <= 52 {
        conn.execute_batch(MCP_INDEX_DDL)?;
    }

    Ok(())
}
