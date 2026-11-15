use rusqlite::Connection;

use crate::support::schema_undo as base;
use crate::support::schema_undo_agent_limits as agent_limits;
use crate::support::schema_undo_background_tasks as background_tasks;
use crate::support::schema_undo_cache_notice as cache_notice;
use crate::support::schema_undo_chat_order as chat_order;
use crate::support::schema_undo_clone_url as clone_url;
use crate::support::schema_undo_find_hidden as find_hidden;
use crate::support::schema_undo_idle_compaction as idle_compaction;
use crate::support::schema_undo_own_mcp as own_mcp;
use crate::support::schema_undo_shelf as shelf;
use crate::support::schema_undo_show_default as show_default;
use crate::support::schema_undo_show_enabled as show_enabled;
use crate::support::{
    schema_undo_abandoned as abandoned, schema_undo_accounts as accounts, schema_undo_acp as acp,
    schema_undo_agent_mcp as agent_mcp, schema_undo_agent_options as agent_options,
    schema_undo_agent_updates as agent_updates, schema_undo_attachments as attachments,
    schema_undo_auto_resume as auto_resume, schema_undo_bookmarks as bookmarks,
    schema_undo_checkpoint_recovery as checkpoint_recovery,
    schema_undo_checkpoint_safety as checkpoint_safety, schema_undo_checkpoints as checkpoints,
    schema_undo_create_fetch as create_fetch, schema_undo_cursor as cursor,
    schema_undo_groups as groups, schema_undo_handoff as handoff, schema_undo_import as import,
    schema_undo_inputs as inputs, schema_undo_merge_methods as merge_methods,
    schema_undo_name_bytes as name_bytes, schema_undo_owned_processes as owned_processes,
    schema_undo_pr_drafts as pr_drafts, schema_undo_project_defaults as project_defaults,
    schema_undo_proof_keys as proof_keys, schema_undo_push_owners as push_owners,
    schema_undo_recent as recent, schema_undo_rewind_settlement as rewind_settlement,
    schema_undo_rewinds as rewinds, schema_undo_run_end_seq as run_end_seq,
    schema_undo_run_ends as run_ends, schema_undo_run_retries as run_retries,
    schema_undo_run_spawns as run_spawns, schema_undo_schedule as schedule,
    schema_undo_schedule_operation as schedule_operation,
    schema_undo_session_owners as session_owners, schema_undo_shared as shared,
    schema_undo_shared_owner as shared_owner, schema_undo_stash_restores as stash_restores,
    schema_undo_terminal as terminal, schema_undo_transcript_boundary as transcript_boundary,
    schema_undo_transfer as transfer, schema_undo_transfer_account as transfer_account,
    schema_undo_turns_covering as turns_covering,
    schema_undo_worktree_settings as worktree_settings,
};

type Undo = fn(&Connection);

/* newest first; each row removes its version's step */
const UNDO_STEPS: &[(i64, Undo)] = &[
    (78, shelf::undo_shelf),
    (77, idle_compaction::undo_idle_compaction),
    (76, cache_notice::undo_cache_notice),
    (75, own_mcp::undo_own_mcp),
    (74, show_default::undo_show_default_on),
    (73, background_tasks::undo_background_tasks),
    (72, show_enabled::undo_show_enabled),
    (71, clone_url::undo_clone_url),
    (70, find_hidden::undo_find_hidden),
    (69, agent_limits::undo_agent_limits),
    (68, chat_order::undo_chat_order),
    (67, proof_keys::undo_proof_keys),
    (66, agent_options::undo_agent_options),
    (65, owned_processes::undo_owned_processes),
    (64, auto_resume::undo_auto_resume),
    (63, transcript_boundary::undo_transcript_boundary),
    (62, transfer_account::undo_transfer_account),
    (61, session_owners::undo_session_owners),
    (60, run_end_seq::undo_run_end_seq),
    (59, project_defaults::undo_project_defaults),
    (58, run_spawns::undo_run_spawns),
    (57, name_bytes::undo_name_bytes),
    (56, create_fetch::undo_v56),
    (55, run_retries::undo_run_retries),
    (54, agent_updates::undo_v54),
    (49, cursor::undo_v49),
    (48, abandoned::undo_v48),
    (47, run_ends::undo_v47),
    (45, worktree_settings::undo_v45),
    (44, turns_covering::undo_v44),
    (43, shared_owner::undo_v43),
    (42, schedule_operation::undo_v42),
    (41, transfer::undo_v41),
    (40, accounts::undo_v40),
    (39, handoff::undo_v39),
    (38, acp::undo_v38),
    (37, agent_mcp::undo_v37),
    (36, groups::undo_v36),
    (35, terminal::undo_v35),
    (34, schedule::undo_v34),
    (33, pr_drafts::undo_v33),
    (32, rewind_settlement::undo_v32),
    (31, checkpoint_recovery::undo_v31),
    (30, checkpoint_safety::undo_v30),
    (29, rewinds::undo_v29),
    (28, merge_methods::undo_v28),
    (27, checkpoints::undo_v27),
    (26, shared::undo_v26),
    (25, bookmarks::undo_v25),
    (24, stash_restores::undo_v24),
    (23, push_owners::undo_v23),
    (22, attachments::undo_v22),
    (21, import::undo_v21),
    (20, inputs::undo_v20),
    (19, recent::undo_v19),
    (18, recent::undo_v18),
    (17, base::undo_v17),
    (16, base::undo_v16),
    (15, base::undo_v15),
    (14, base::undo_v14),
    (13, base::undo_v13),
    (12, base::undo_v12),
    (11, base::undo_v11),
    (10, base::undo_v10),
    (9, base::undo_v9),
    (8, base::undo_v8),
];

/* run before any undo so refusals change nothing */
const UNDO_CHECKS: &[(i64, Undo)] = &[
    (20, inputs::refuse_v20),
    (42, schedule_operation::refuse_v42),
];

fn stored_version(conn: &Connection) -> i64 {
    conn.query_row("SELECT schema_version FROM environment", [], |row| {
        row.get(0)
    })
    .unwrap()
}

fn rows_between(rows: &[(i64, Undo)], target: i64, current: i64) -> Vec<Undo> {
    rows.iter()
        .filter(|(version, _)| *version > target && *version <= current)
        .map(|(_, undo)| *undo)
        .collect()
}

/* leaves the database exactly as `target` shaped it */
pub fn undo_to(conn: &Connection, target: i64) {
    let current = stored_version(conn);

    for check in rows_between(UNDO_CHECKS, target, current) {
        check(conn);
    }

    for undo in rows_between(UNDO_STEPS, target, current) {
        undo(conn);
    }

    assert_eq!(
        stored_version(conn),
        target,
        "no undo row lands on v{target}"
    );
}
