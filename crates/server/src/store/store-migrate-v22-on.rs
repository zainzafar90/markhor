use crate::store::migrate::Step;
use crate::store::schema_abandoned::ABANDONED_DDL;
use crate::store::schema_accounts::ACCOUNTS_DDL;
use crate::store::schema_agent_limits::{V_AGENT_LIMITS, add_agent_limits};
use crate::store::schema_agent_mcp::AGENT_MCP_DDL;
use crate::store::schema_agent_options::{V_AGENT_OPTIONS, add_agent_options};
use crate::store::schema_agent_updates::{AGENT_UPDATES_DDL, V_AGENT_UPDATES};
use crate::store::schema_approval_session::allow_approval_session;
use crate::store::schema_auto_resume::{V_AUTO_RESUME, add_auto_resume};
use crate::store::schema_background_tasks::{V_BACKGROUND_TASKS, add_background_tasks};
use crate::store::schema_bookmarks::BOOKMARKS_DDL;
use crate::store::schema_cache_notice::{
    V_CACHE_NOTICE, add_cache_notice_columns, backfill_cache_notice,
};
use crate::store::schema_chat_order::{V_CHAT_ORDER, add_chat_order};
use crate::store::schema_checkpoint_names::{V_NAME_BYTES, add_missing_column, add_name_bytes};
use crate::store::schema_checkpoint_recovery::CHECKPOINT_RECOVERY_DDL;
use crate::store::schema_checkpoint_safety::CHECKPOINT_SAFETY_DDL;
use crate::store::schema_checkpoints::CHECKPOINTS_DDL;
use crate::store::schema_clone_url::{V_CLONE_URL, add_clone_url};
use crate::store::schema_create_fetch::V_CREATE_FETCH;
use crate::store::schema_fence::FENCE_DDL;
use crate::store::schema_find_hidden::{V_FIND_HIDDEN, add_find_hidden};
use crate::store::schema_groups::GROUPS_DDL;
use crate::store::schema_handoff::{HANDOFF_BACKFILL, HANDOFF_DDL};
use crate::store::schema_harness::{allow_acp_harness, allow_cursor_harness};
use crate::store::schema_idle_compaction::{V_IDLE_COMPACTION, add_idle_compaction};
use crate::store::schema_mcp_index::MCP_INDEX_DDL;
use crate::store::schema_merge_methods::MERGE_METHODS_DDL;
use crate::store::schema_own_mcp::{V_OWN_MCP, add_own_mcp_enabled};
use crate::store::schema_owned_processes::{V_OWNED_PROCESSES, add_owned_processes};
use crate::store::schema_pr_draft_revision::PR_DRAFT_REVISION_DDL;
use crate::store::schema_pr_drafts::PR_DRAFTS_DDL;
use crate::store::schema_project_defaults::{V_PROJECT_DEFAULTS, add_project_defaults};
use crate::store::schema_proof_keys::{PROOF_KEYS_DDL, V_PROOF_KEYS};
use crate::store::schema_push::PUSH_OWNERS_DDL;
use crate::store::schema_rewind_settlement::REWIND_SETTLEMENT_DDL;
use crate::store::schema_rewinds::REWINDS_DDL;
use crate::store::schema_run_end_seq::{V_RUN_END_SEQ, add_run_end_seq};
use crate::store::schema_run_ends::RUN_ENDS_DDL;
use crate::store::schema_run_retries::{RUN_RETRIES_DDL, V_RUN_RETRIES};
use crate::store::schema_run_spawns::{RUN_SPAWNS_DDL, V_RUN_SPAWNS};
use crate::store::schema_schedule::SCHEDULE_DDL;
use crate::store::schema_schedule_operation::SCHEDULE_OPERATION_DDL;
use crate::store::schema_session_grant::add_session_grant;
use crate::store::schema_session_owners::{SESSION_OWNERS_DDL, V_SESSION_OWNERS};
use crate::store::schema_shared::{SHARED_PROCESSES_DDL, STEER_RUN_DDL};
use crate::store::schema_shared_owner::SHARED_OWNER_DDL;
use crate::store::schema_shelf::{V_SHELF, add_shelf};
use crate::store::schema_show_enabled::{
    V_SHOW_DEFAULT_ON, V_SHOW_ENABLED, add_show_enabled, turn_show_default_on,
};
use crate::store::schema_stash::STASH_RESTORES_DDL;
use crate::store::schema_terminal::TERMINAL_GROUPS_DDL;
use crate::store::schema_tool_facts::add_tool_facts;
use crate::store::schema_transcript_boundary::{TRANSCRIPT_BOUNDARY_DDL, V_TRANSCRIPT_BOUNDARY};
use crate::store::schema_transfer::TRANSFER_DDL;
use crate::store::schema_transfer_account::{V_TRANSFER_ACCOUNT, add_transfer_account};
use crate::store::schema_turns::TURNS_COVERING_DDL;
use crate::store::schema_worktree_moves::WORKTREE_MOVES_DDL;
use crate::store::schema_worktree_settings::WORKTREE_SETTINGS_DDL;

pub const STEPS_FROM_V22: &[(i64, Step)] = &[
    (23, |conn, _| Ok(conn.execute_batch(PUSH_OWNERS_DDL)?)),
    (24, |conn, _| Ok(conn.execute_batch(STASH_RESTORES_DDL)?)),
    (25, |conn, _| Ok(conn.execute_batch(BOOKMARKS_DDL)?)),
    (26, |conn, _| {
        conn.execute_batch(STEER_RUN_DDL)?;
        conn.execute_batch(SHARED_PROCESSES_DDL)?;
        Ok(())
    }),
    (27, |conn, _| Ok(conn.execute_batch(CHECKPOINTS_DDL)?)),
    (28, |conn, _| Ok(conn.execute_batch(MERGE_METHODS_DDL)?)),
    (29, |conn, _| Ok(conn.execute_batch(REWINDS_DDL)?)),
    (30, |conn, from| {
        if from < 27 {
            return Ok(());
        }

        conn.execute_batch(CHECKPOINT_SAFETY_DDL)?;
        Ok(())
    }),
    (31, |conn, _| {
        Ok(conn.execute_batch(CHECKPOINT_RECOVERY_DDL)?)
    }),
    (32, |conn, _| Ok(conn.execute_batch(REWIND_SETTLEMENT_DDL)?)),
    (33, |conn, _| Ok(conn.execute_batch(PR_DRAFTS_DDL)?)),
    (34, |conn, _| Ok(conn.execute_batch(SCHEDULE_DDL)?)),
    (35, |conn, _| Ok(conn.execute_batch(TERMINAL_GROUPS_DDL)?)),
    (36, |conn, _| Ok(conn.execute_batch(GROUPS_DDL)?)),
    (37, |conn, _| Ok(conn.execute_batch(AGENT_MCP_DDL)?)),
    (38, |conn, _| allow_acp_harness(conn)),
    (39, |conn, _| {
        conn.execute_batch(HANDOFF_DDL)?;
        conn.execute_batch(HANDOFF_BACKFILL)?;
        Ok(())
    }),
    (40, |conn, _| Ok(conn.execute_batch(ACCOUNTS_DDL)?)),
    (41, |conn, _| Ok(conn.execute_batch(TRANSFER_DDL)?)),
    (42, |conn, _| {
        conn.execute_batch(SCHEDULE_OPERATION_DDL)?;
        conn.execute_batch(PR_DRAFT_REVISION_DDL)?;
        Ok(())
    }),
    (43, |conn, _| {
        conn.execute_batch(SHARED_OWNER_DDL)?;
        conn.execute_batch(FENCE_DDL)?;
        Ok(())
    }),
    (44, |conn, _| Ok(conn.execute_batch(TURNS_COVERING_DDL)?)),
    (45, |conn, _| Ok(conn.execute_batch(WORKTREE_SETTINGS_DDL)?)),
    (46, |conn, _| Ok(conn.execute_batch(WORKTREE_MOVES_DDL)?)),
    (47, |conn, _| Ok(conn.execute_batch(RUN_ENDS_DDL)?)),
    (48, |conn, _| Ok(conn.execute_batch(ABANDONED_DDL)?)),
    (49, |conn, _| allow_cursor_harness(conn)),
    (50, |conn, _| allow_approval_session(conn)),
    (51, |conn, _| add_tool_facts(conn)),
    (52, |conn, _| add_session_grant(conn)),
    (53, |conn, _| Ok(conn.execute_batch(MCP_INDEX_DDL)?)),
    (V_AGENT_UPDATES, |conn, _| {
        Ok(conn.execute_batch(AGENT_UPDATES_DDL)?)
    }),
    (V_RUN_RETRIES, |conn, _| {
        Ok(conn.execute_batch(RUN_RETRIES_DDL)?)
    }),
    (V_CREATE_FETCH, |conn, _| {
        add_missing_column(conn, "conversations", "base_fetch", "TEXT")
    }),
    (V_NAME_BYTES, |conn, _| add_name_bytes(conn)),
    (V_RUN_SPAWNS, |conn, _| {
        Ok(conn.execute_batch(RUN_SPAWNS_DDL)?)
    }),
    (V_PROJECT_DEFAULTS, |conn, _| add_project_defaults(conn)),
    (V_RUN_END_SEQ, |conn, _| add_run_end_seq(conn)),
    (V_SESSION_OWNERS, |conn, _| {
        Ok(conn.execute_batch(SESSION_OWNERS_DDL)?)
    }),
    (V_TRANSFER_ACCOUNT, |conn, _| add_transfer_account(conn)),
    (V_TRANSCRIPT_BOUNDARY, |conn, _| {
        Ok(conn.execute_batch(TRANSCRIPT_BOUNDARY_DDL)?)
    }),
    (V_AUTO_RESUME, |conn, _| add_auto_resume(conn)),
    (V_OWNED_PROCESSES, |conn, _| add_owned_processes(conn)),
    (V_AGENT_OPTIONS, |conn, _| add_agent_options(conn)),
    (V_PROOF_KEYS, |conn, _| {
        Ok(conn.execute_batch(PROOF_KEYS_DDL)?)
    }),
    (V_CHAT_ORDER, |conn, _| add_chat_order(conn)),
    (V_AGENT_LIMITS, |conn, _| add_agent_limits(conn)),
    (V_FIND_HIDDEN, |conn, _| add_find_hidden(conn)),
    (V_CLONE_URL, |conn, _| add_clone_url(conn)),
    (V_SHOW_ENABLED, |conn, _| add_show_enabled(conn)),
    (V_BACKGROUND_TASKS, |conn, _| add_background_tasks(conn)),
    (V_SHOW_DEFAULT_ON, |conn, _| turn_show_default_on(conn)),
    (V_OWN_MCP, |conn, _| add_own_mcp_enabled(conn)),
    (V_CACHE_NOTICE, |conn, _| {
        add_cache_notice_columns(conn)?;
        backfill_cache_notice(conn)
    }),
    (V_IDLE_COMPACTION, |conn, _| add_idle_compaction(conn)),
    (V_SHELF, |conn, _| add_shelf(conn)),
];
