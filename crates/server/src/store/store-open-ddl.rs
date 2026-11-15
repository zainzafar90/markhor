use rusqlite::Transaction;

use crate::op_error::OpError;
use crate::store::schema::{APPROVALS_DDL, DDL, TITLES_DDL, search_ddl};
use crate::store::schema_abandoned::ABANDONED_DDL;
use crate::store::schema_accounts::ACCOUNTS_DDL;
use crate::store::schema_agent_limits::add_agent_limits;
use crate::store::schema_agent_mcp::AGENT_MCP_DDL;
use crate::store::schema_agent_options::add_agent_options;
use crate::store::schema_agent_updates::AGENT_UPDATES_DDL;
use crate::store::schema_approval_session::allow_approval_session;
use crate::store::schema_attachments::ATTACHMENTS_DDL;
use crate::store::schema_auto_resume::add_auto_resume;
use crate::store::schema_background_tasks::add_background_tasks;
use crate::store::schema_bookmarks::BOOKMARKS_DDL;
use crate::store::schema_cache_notice::add_cache_notice_columns;
use crate::store::schema_chat_order::add_chat_order;
use crate::store::schema_checkpoint_names::add_name_bytes;
use crate::store::schema_checkpoints::CHECKPOINTS_DDL;
use crate::store::schema_clone_url::add_clone_url;
use crate::store::schema_controls::CONTROLS_DDL;
use crate::store::schema_create_fetch::CREATE_FETCH_DDL;
use crate::store::schema_fence::FENCE_DDL;
use crate::store::schema_find_hidden::add_find_hidden;
use crate::store::schema_groups::GROUPS_DDL;
use crate::store::schema_handoff::HANDOFF_DDL;
use crate::store::schema_harness::ACP_AGENT_DDL;
use crate::store::schema_idle_compaction::add_idle_compaction;
use crate::store::schema_import::IMPORT_DDL;
use crate::store::schema_inputs::INPUTS_DDL;
use crate::store::schema_limits::LIMITS_DDL;
use crate::store::schema_marks::MARKS_DDL;
use crate::store::schema_mcp_index::MCP_INDEX_DDL;
use crate::store::schema_merge_methods::MERGE_METHODS_DDL;
use crate::store::schema_own_mcp::add_own_mcp_enabled;
use crate::store::schema_owned_processes::add_owned_processes;
use crate::store::schema_pr_draft_revision::PR_DRAFT_REVISION_DDL;
use crate::store::schema_pr_drafts::PR_DRAFTS_DDL;
use crate::store::schema_project_defaults::add_project_defaults;
use crate::store::schema_proof_keys::PROOF_KEYS_DDL;
use crate::store::schema_push::{PUSH_DDL, PUSH_OWNERS_DDL};
use crate::store::schema_rewind_settlement::REWIND_SETTLEMENT_DDL;
use crate::store::schema_rewinds::REWINDS_DDL;
use crate::store::schema_run_end_seq::add_run_end_seq;
use crate::store::schema_run_ends::RUN_ENDS_DDL;
use crate::store::schema_run_retries::RUN_RETRIES_DDL;
use crate::store::schema_run_spawns::RUN_SPAWNS_DDL;
use crate::store::schema_runs::{QUESTIONS_DDL, RECOVERY_DDL, RUNS_DDL};
use crate::store::schema_schedule::SCHEDULE_DDL;
use crate::store::schema_schedule_operation::SCHEDULE_OPERATION_DDL;
use crate::store::schema_scripts::SCRIPTS_DDL;
use crate::store::schema_session_grant::add_session_grant;
use crate::store::schema_session_owners::SESSION_OWNERS_DDL;
use crate::store::schema_settings::{SETTINGS_DDL, SETTINGS_REVISION_DDL};
use crate::store::schema_shared::{SHARED_PROCESSES_DDL, STEER_RUN_DDL};
use crate::store::schema_shared_owner::SHARED_OWNER_DDL;
use crate::store::schema_shelf::add_shelf;
use crate::store::schema_show_enabled::add_show_enabled;
use crate::store::schema_stash::{STASH_DDL, STASH_RESTORES_DDL};
use crate::store::schema_terminal::TERMINAL_GROUPS_DDL;
use crate::store::schema_tool_facts::add_tool_facts;
use crate::store::schema_transcript_boundary::TRANSCRIPT_BOUNDARY_DDL;
use crate::store::schema_transfer::TRANSFER_DDL;
use crate::store::schema_transfer_account::add_transfer_account;
use crate::store::schema_turns::{TURNS_COVERING_DDL, TURNS_DDL};
use crate::store::schema_usage::USAGE_DDL;
use crate::store::schema_warm::WARM_DDL;
use crate::store::schema_workspace::WORKSPACE_DDL;
use crate::store::schema_worktree_moves::WORKTREE_MOVES_DDL;
use crate::store::schema_worktree_settings::WORKTREE_SETTINGS_DDL;

/* every table a fresh database starts with */
pub fn create_schema(tx: &Transaction) -> Result<(), OpError> {
    tx.execute_batch(DDL)?;
    tx.execute_batch(&search_ddl())?;
    tx.execute_batch(APPROVALS_DDL)?;
    allow_approval_session(tx)?;
    add_session_grant(tx)?;
    tx.execute_batch(RUNS_DDL)?;
    tx.execute_batch(RECOVERY_DDL)?;
    tx.execute_batch(TITLES_DDL)?;
    tx.execute_batch(QUESTIONS_DDL)?;
    tx.execute_batch(WORKSPACE_DDL)?;
    tx.execute_batch(SETTINGS_DDL)?;
    tx.execute_batch(USAGE_DDL)?;
    tx.execute_batch(LIMITS_DDL)?;
    tx.execute_batch(MCP_INDEX_DDL)?;
    tx.execute_batch(AGENT_UPDATES_DDL)?;
    tx.execute_batch(CREATE_FETCH_DDL)?;
    tx.execute_batch(SETTINGS_REVISION_DDL)?;
    tx.execute_batch(MARKS_DDL)?;
    tx.execute_batch(CONTROLS_DDL)?;
    tx.execute_batch(WARM_DDL)?;
    tx.execute_batch(PUSH_DDL)?;
    tx.execute_batch(PUSH_OWNERS_DDL)?;
    tx.execute_batch(SCRIPTS_DDL)?;
    tx.execute_batch(STASH_DDL)?;
    tx.execute_batch(STASH_RESTORES_DDL)?;
    tx.execute_batch(TURNS_DDL)?;
    tx.execute_batch(INPUTS_DDL)?;
    tx.execute_batch(IMPORT_DDL)?;
    tx.execute_batch(ATTACHMENTS_DDL)?;
    tx.execute_batch(STEER_RUN_DDL)?;
    tx.execute_batch(SHARED_PROCESSES_DDL)?;
    tx.execute_batch(BOOKMARKS_DDL)?;
    tx.execute_batch(CHECKPOINTS_DDL)?;
    for ddl in [
        MERGE_METHODS_DDL,
        REWINDS_DDL,
        REWIND_SETTLEMENT_DDL,
        PR_DRAFTS_DDL,
        SCHEDULE_DDL,
        TERMINAL_GROUPS_DDL,
        GROUPS_DDL,
        AGENT_MCP_DDL,
        ACP_AGENT_DDL,
        HANDOFF_DDL,
        ACCOUNTS_DDL,
        TRANSFER_DDL,
        SCHEDULE_OPERATION_DDL,
        PR_DRAFT_REVISION_DDL,
        SHARED_OWNER_DDL,
        FENCE_DDL,
        TURNS_COVERING_DDL,
        WORKTREE_SETTINGS_DDL,
        WORKTREE_MOVES_DDL,
        RUN_ENDS_DDL,
        ABANDONED_DDL,
        RUN_RETRIES_DDL,
        RUN_SPAWNS_DDL,
        SESSION_OWNERS_DDL,
        TRANSCRIPT_BOUNDARY_DDL,
        PROOF_KEYS_DDL,
    ] {
        tx.execute_batch(ddl)?;
    }

    add_tool_facts(tx)?;
    add_name_bytes(tx)?;
    add_project_defaults(tx)?;
    add_run_end_seq(tx)?;
    add_transfer_account(tx)?;
    add_auto_resume(tx)?;
    add_owned_processes(tx)?;
    add_agent_options(tx)?;
    add_chat_order(tx)?;
    add_agent_limits(tx)?;
    add_find_hidden(tx)?;
    add_clone_url(tx)?;
    add_show_enabled(tx)?;
    add_background_tasks(tx)?;
    add_own_mcp_enabled(tx)?;
    add_cache_notice_columns(tx)?;
    add_idle_compaction(tx)?;
    add_shelf(tx)?;

    Ok(())
}
