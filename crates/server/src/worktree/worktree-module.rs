#[path = "worktree-add.rs"]
pub mod add;
#[path = "worktree-add-rollback.rs"]
pub mod add_rollback;
#[path = "worktree-base.rs"]
pub mod base;
#[path = "worktree-base-fallback.rs"]
pub mod base_fallback;
#[path = "worktree-base-list.rs"]
pub mod base_list;
#[path = "worktree-branch-name.rs"]
pub mod branch_name;
#[path = "worktree-cleanup.rs"]
pub mod cleanup;
#[path = "worktree-cleanup-run.rs"]
pub mod cleanup_run;
#[path = "worktree-config.rs"]
pub mod config;
#[path = "worktree-config-set.rs"]
pub mod config_set;
#[path = "worktree-create.rs"]
pub mod create;
#[path = "worktree-ctx.rs"]
pub mod ctx;
#[path = "worktree-dependents.rs"]
pub mod dependents;
#[path = "worktree-discard.rs"]
pub mod discard;
#[path = "worktree-env-copy.rs"]
pub mod env_copy;
#[path = "worktree-folder.rs"]
pub mod folder;
#[path = "worktree-force.rs"]
pub mod force;
#[path = "worktree-guards.rs"]
pub mod guards;
#[path = "worktree-legacy-status.rs"]
pub mod legacy_status;
#[path = "worktree-list.rs"]
pub mod list;
#[path = "worktree-maintenance.rs"]
pub mod maintenance;
#[path = "worktree-merged.rs"]
pub mod merged;
#[path = "worktree-move-admission.rs"]
pub mod move_admission;
#[path = "worktree-move-local.rs"]
pub mod move_local;
#[path = "worktree-move-new.rs"]
pub mod move_new;
#[path = "worktree-new-chats.rs"]
pub mod new_chats;
#[path = "worktree-patch.rs"]
pub mod patch;
#[path = "worktree-pr-base.rs"]
pub mod pr_base;
#[path = "worktree-reconcile.rs"]
pub mod reconcile;
#[path = "worktree-remove.rs"]
pub mod remove;
#[path = "worktree-rename.rs"]
pub mod rename;
#[path = "worktree-replace.rs"]
pub mod replace;
#[path = "worktree-reuse.rs"]
pub mod reuse;
#[path = "worktree-root.rs"]
pub mod root;
#[path = "worktree-root-pin.rs"]
pub mod root_pin;
#[path = "worktree-row.rs"]
pub mod row;
#[path = "worktree-setup-run.rs"]
pub mod setup_run;
#[path = "worktree-setup-steps.rs"]
pub mod setup_steps;
#[path = "worktree-size.rs"]
pub mod size;
#[path = "worktree-stale.rs"]
pub mod stale;
#[path = "worktree-status.rs"]
pub mod status;
#[path = "worktree-status-batch.rs"]
pub mod status_batch;
#[path = "worktree-status-cache.rs"]
pub mod status_cache;
#[path = "worktree-text.rs"]
pub mod text;
#[path = "worktree-walk.rs"]
pub mod walk;

#[cfg(test)]
#[path = "worktree-list-safety-tests.rs"]
mod list_safety_tests;

#[cfg(test)]
#[path = "worktree-performance-tests.rs"]
mod performance_tests;

#[cfg(test)]
#[path = "worktree-base-safety-tests.rs"]
mod base_safety_tests;

#[cfg(test)]
#[path = "worktree-move-test-world.rs"]
mod move_test_world;

#[cfg(test)]
#[path = "worktree-move-data-tests.rs"]
mod move_data_tests;

#[cfg(test)]
#[path = "worktree-move-recovery-tests.rs"]
mod move_recovery_tests;

#[cfg(test)]
#[path = "worktree-move-schema-tests.rs"]
mod move_schema_tests;

#[path = "worktree-env-write.rs"]
pub mod env_write;

#[path = "worktree-move-ignored.rs"]
pub mod move_ignored;

#[path = "worktree-move-flush.rs"]
pub mod move_flush;

#[path = "worktree-move-state.rs"]
pub mod move_state;

#[path = "worktree-move-recover.rs"]
pub mod move_recover;

#[path = "worktree-untracked-copy.rs"]
pub mod untracked_copy;

#[cfg(test)]
#[path = "worktree-admission-tests.rs"]
mod admission_tests;
#[cfg(test)]
#[path = "worktree-reuse-tests.rs"]
mod reuse_tests;

#[cfg(test)]
#[path = "worktree-folder-tests.rs"]
mod folder_tests;

#[cfg(test)]
#[path = "worktree-queued-admission-tests.rs"]
mod queued_admission_tests;

#[cfg(test)]
#[path = "worktree-pending-admission-tests.rs"]
mod pending_admission_tests;

#[cfg(test)]
#[path = "worktree-move-state-tests.rs"]
mod move_state_tests;

#[cfg(test)]
#[path = "worktree-reuse-replay-tests.rs"]
mod reuse_replay_tests;

#[cfg(test)]
#[path = "worktree-ignored-removal-tests.rs"]
mod ignored_removal_tests;

#[cfg(test)]
#[path = "worktree-root-swap-tests.rs"]
mod root_swap_tests;

#[cfg(test)]
#[path = "worktree-debug-performance-tests.rs"]
mod debug_performance_tests;

#[cfg(test)]
#[path = "worktree-folder-admission-tests.rs"]
mod folder_admission_tests;

#[cfg(test)]
#[path = "worktree-terminal-cwd-tests.rs"]
mod terminal_cwd_tests;

#[cfg(test)]
#[path = "worktree-review-probe-tests.rs"]
mod review_probe_tests;

#[cfg(test)]
#[path = "worktree-creation-admission-tests.rs"]
mod creation_admission_tests;

#[cfg(test)]
#[path = "worktree-move-race-tests.rs"]
mod move_race_tests;

#[cfg(test)]
#[path = "worktree-terminal-race-tests.rs"]
mod terminal_race_tests;

#[cfg(test)]
#[path = "worktree-overlap-admission-tests.rs"]
mod overlap_admission_tests;
