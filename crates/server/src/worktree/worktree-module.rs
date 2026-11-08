#[path = "create/worktree-add.rs"]
pub mod add;
#[path = "create/worktree-add-rollback.rs"]
pub mod add_rollback;
#[path = "create/worktree-failed-add.rs"]
pub mod failed_add;
#[path = "create/worktree-base.rs"]
pub mod base;
#[path = "create/worktree-base-fallback.rs"]
pub mod base_fallback;
#[path = "create/worktree-base-list.rs"]
pub mod base_list;
#[path = "create/worktree-branch-name.rs"]
pub mod branch_name;
#[path = "cleanup/worktree-cleanup.rs"]
pub mod cleanup;
#[path = "cleanup/worktree-cleanup-run.rs"]
pub mod cleanup_run;
#[path = "registry/worktree-config.rs"]
pub mod config;
#[path = "registry/worktree-config-set.rs"]
pub mod config_set;
#[path = "create/worktree-create.rs"]
pub mod create;
#[path = "registry/worktree-ctx.rs"]
pub mod ctx;
#[path = "cleanup/worktree-dependents.rs"]
pub mod dependents;
#[path = "cleanup/worktree-discard.rs"]
pub mod discard;
#[path = "create/worktree-env-copy.rs"]
pub mod env_copy;
#[path = "admission/worktree-folder.rs"]
pub mod folder;
#[path = "cleanup/worktree-force.rs"]
pub mod force;
#[path = "admission/worktree-guards.rs"]
pub mod guards;
#[path = "registry/worktree-legacy-status.rs"]
pub mod legacy_status;
#[path = "registry/worktree-list.rs"]
pub mod list;
#[path = "registry/worktree-maintenance.rs"]
pub mod maintenance;
#[path = "cleanup/worktree-held.rs"]
pub mod held;
#[path = "cleanup/worktree-merged.rs"]
pub mod merged;
#[path = "move/worktree-move-admission.rs"]
pub mod move_admission;
#[path = "move/worktree-move-local.rs"]
pub mod move_local;
#[path = "move/worktree-move-new.rs"]
pub mod move_new;
#[path = "create/worktree-new-chats.rs"]
pub mod new_chats;
#[path = "registry/worktree-patch.rs"]
pub mod patch;
#[path = "create/worktree-pr-base.rs"]
pub mod pr_base;
#[path = "registry/worktree-reconcile.rs"]
pub mod reconcile;
#[path = "cleanup/worktree-remove.rs"]
pub mod remove;
#[path = "registry/worktree-rename.rs"]
pub mod rename;
#[path = "create/worktree-replace.rs"]
pub mod replace;
#[path = "create/worktree-reuse.rs"]
pub mod reuse;
#[path = "admission/worktree-root.rs"]
pub mod root;
#[path = "admission/worktree-root-pin.rs"]
pub mod root_pin;
#[path = "registry/worktree-row.rs"]
pub mod row;
#[path = "create/worktree-setup-run.rs"]
pub mod setup_run;
#[path = "create/worktree-setup-steps.rs"]
pub mod setup_steps;
#[path = "cleanup/worktree-size.rs"]
pub mod size;
#[path = "cleanup/worktree-stale.rs"]
pub mod stale;
#[path = "registry/worktree-status.rs"]
pub mod status;
#[path = "registry/worktree-status-batch.rs"]
pub mod status_batch;
#[path = "registry/worktree-status-cache.rs"]
pub mod status_cache;
#[path = "registry/worktree-text.rs"]
pub mod text;
#[path = "registry/worktree-walk.rs"]
pub mod walk;

#[cfg(test)]
#[path = "registry/worktree-list-safety-tests.rs"]
mod list_safety_tests;

#[cfg(test)]
#[path = "admission/worktree-performance-tests.rs"]
mod performance_tests;

#[cfg(test)]
#[path = "create/worktree-base-safety-tests.rs"]
mod base_safety_tests;

#[cfg(test)]
#[path = "move/worktree-move-test-world.rs"]
mod move_test_world;

#[cfg(test)]
#[path = "move/worktree-move-data-tests.rs"]
mod move_data_tests;

#[cfg(test)]
#[path = "move/worktree-move-recovery-tests.rs"]
mod move_recovery_tests;

#[path = "create/worktree-env-write.rs"]
pub mod env_write;

#[path = "move/worktree-move-ignored.rs"]
pub mod move_ignored;

#[path = "move/worktree-move-submodules.rs"]
pub mod move_submodules;

#[path = "move/worktree-move-flush.rs"]
pub mod move_flush;

#[path = "move/worktree-move-state.rs"]
pub mod move_state;

#[path = "move/worktree-move-recover.rs"]
pub mod move_recover;

#[path = "create/worktree-untracked-copy.rs"]
pub mod untracked_copy;

#[cfg(test)]
#[path = "admission/worktree-admission-tests.rs"]
mod admission_tests;
#[cfg(test)]
#[path = "create/worktree-reuse-tests.rs"]
mod reuse_tests;

#[cfg(test)]
#[path = "admission/worktree-folder-tests.rs"]
mod folder_tests;

#[cfg(test)]
#[path = "admission/worktree-queued-admission-tests.rs"]
mod queued_admission_tests;

#[cfg(test)]
#[path = "admission/worktree-pending-admission-tests.rs"]
mod pending_admission_tests;

#[cfg(test)]
#[path = "move/worktree-move-state-tests.rs"]
mod move_state_tests;

#[cfg(test)]
#[path = "move/worktree-move-guard-tests.rs"]
mod move_guard_tests;

#[cfg(test)]
#[path = "move/worktree-move-submodules-tests.rs"]
mod move_submodules_tests;

#[cfg(test)]
#[path = "create/worktree-reuse-replay-tests.rs"]
mod reuse_replay_tests;

#[cfg(test)]
#[path = "cleanup/worktree-held-tests.rs"]
mod held_tests;

#[cfg(test)]
#[path = "cleanup/worktree-ignored-removal-tests.rs"]
mod ignored_removal_tests;

#[cfg(test)]
#[path = "admission/worktree-root-swap-tests.rs"]
mod root_swap_tests;

#[cfg(test)]
#[path = "admission/worktree-debug-performance-tests.rs"]
mod debug_performance_tests;

#[cfg(test)]
#[path = "admission/worktree-folder-admission-tests.rs"]
mod folder_admission_tests;

#[cfg(test)]
#[path = "admission/worktree-terminal-cwd-tests.rs"]
mod terminal_cwd_tests;

#[cfg(test)]
#[path = "admission/worktree-review-probe-tests.rs"]
mod review_probe_tests;

#[cfg(test)]
#[path = "create/worktree-creation-admission-tests.rs"]
mod creation_admission_tests;

#[cfg(test)]
#[path = "move/worktree-move-race-tests.rs"]
mod move_race_tests;

#[cfg(test)]
#[path = "admission/worktree-terminal-race-tests.rs"]
mod terminal_race_tests;

#[cfg(test)]
#[path = "admission/worktree-overlap-admission-tests.rs"]
mod overlap_admission_tests;
