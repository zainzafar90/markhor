#[path = "session-approval.rs"]
pub mod session_approval;
#[path = "session-away.rs"]
pub mod session_away;
#[path = "session-away-state.rs"]
pub mod session_away_state;
#[path = "session-check.rs"]
pub mod session_check;
#[path = "session-claim.rs"]
pub mod session_claim;
#[cfg(test)]
#[path = "session-claim-crash-tests.rs"]
mod session_claim_crash_tests;
#[cfg(test)]
#[path = "session-claim-fence-tests.rs"]
mod session_claim_fence_tests;
#[path = "session-claim-keep.rs"]
pub mod session_claim_keep;
#[cfg(test)]
#[path = "session-claim-race-tests.rs"]
mod session_claim_race_tests;
#[cfg(test)]
#[path = "session-claim-server-tests.rs"]
mod session_claim_server_tests;
#[path = "session-claim-steps.rs"]
pub mod session_claim_steps;
#[path = "session-claim-vault.rs"]
pub mod session_claim_vault;
#[path = "session-clock.rs"]
pub mod session_clock;
#[path = "session-connection.rs"]
pub mod session_connection;
#[path = "session-core.rs"]
pub mod session_core;
#[path = "session-deliveries.rs"]
pub mod session_deliveries;
#[path = "session-events.rs"]
pub mod session_events;
#[path = "session-gate.rs"]
pub mod session_gate;
#[cfg(test)]
#[path = "session-generation-tests.rs"]
mod session_generation_tests;
#[path = "session-guard.rs"]
pub mod session_guard;
#[cfg(test)]
#[path = "session-hook.rs"]
pub mod session_hook;
#[path = "session-ids.rs"]
pub mod session_ids;
#[path = "session-lifecycle.rs"]
pub mod session_lifecycle;
#[path = "session-live.rs"]
pub mod session_live;
#[cfg(test)]
#[path = "session-lock-order-tests.rs"]
mod session_lock_order_tests;
#[cfg(test)]
#[path = "session-network-tests.rs"]
mod session_network_tests;
#[path = "session-own-mcp.rs"]
pub mod session_own_mcp;
#[cfg(test)]
#[path = "session-own-mcp-tests.rs"]
mod session_own_mcp_tests;
#[path = "session-pairing.rs"]
pub mod session_pairing;
#[path = "session-pairing-fence.rs"]
pub mod session_pairing_fence;
#[cfg(test)]
#[path = "session-pairing-kit.rs"]
pub mod session_pairing_kit;
#[path = "session-pairing-view.rs"]
pub mod session_pairing_view;
#[path = "session-pinned.rs"]
pub mod session_pinned;
#[path = "session-question.rs"]
pub mod session_question;
#[cfg(test)]
#[path = "session-restart-401-tests.rs"]
mod session_restart_401_tests;
#[path = "session-restore.rs"]
pub mod session_restore;
#[path = "session-resume.rs"]
pub mod session_resume;
#[path = "session-resume-cancel.rs"]
pub mod session_resume_cancel;
#[cfg(test)]
#[path = "session-resume-tests.rs"]
mod session_resume_tests;
#[path = "session-run.rs"]
pub mod session_run;
#[path = "session-schedules.rs"]
pub mod session_schedules;
#[cfg(test)]
#[path = "session-schedules-tests.rs"]
mod session_schedules_tests;
#[path = "session-shared-lock.rs"]
pub mod session_shared_lock;
#[path = "session-shared-settings.rs"]
pub mod session_shared_settings;
#[path = "session-shelf.rs"]
pub mod session_shelf;
#[cfg(test)]
#[path = "session-shelf-tests.rs"]
mod session_shelf_tests;
#[path = "session-state.rs"]
pub mod session_state;
#[cfg(test)]
#[path = "session-stress-tests.rs"]
mod session_stress_tests;
#[path = "session-sync.rs"]
pub mod session_sync;
#[cfg(test)]
#[path = "session-unpair-tests.rs"]
pub(crate) mod session_unpair_tests;
#[path = "session-wipe-owed.rs"]
pub mod session_wipe_owed;

#[cfg(test)]
#[path = "session-check-fence-tests.rs"]
mod session_check_fence_tests;
#[cfg(test)]
#[path = "session-check-kit.rs"]
pub(crate) mod session_check_kit;
#[cfg(test)]
#[path = "session-credential-tests.rs"]
mod session_credential_tests;
#[cfg(test)]
#[path = "session-demo-ask-tests.rs"]
mod session_demo_ask_tests;
#[cfg(test)]
#[path = "session-demo-deny-tests.rs"]
mod session_demo_deny_tests;
#[cfg(test)]
#[path = "session-demo-inbox-tests.rs"]
mod session_demo_inbox_tests;
#[cfg(test)]
#[path = "session-demo-kit.rs"]
pub mod session_demo_kit;
#[cfg(test)]
#[path = "session-demo-run-tests.rs"]
mod session_demo_run_tests;
#[cfg(test)]
#[path = "session-dispatch-kit.rs"]
pub(crate) mod session_dispatch_kit;
#[cfg(test)]
#[path = "session-dispatch-tests.rs"]
mod session_dispatch_tests;
#[cfg(test)]
#[path = "session-fence-401-tests.rs"]
mod session_fence_401_tests;
#[cfg(test)]
#[path = "session-fence-tests.rs"]
mod session_fence_tests;
#[cfg(test)]
#[path = "session-gate-race-tests.rs"]
mod session_gate_race_tests;
#[cfg(test)]
#[path = "session-stale-callback-tests.rs"]
mod session_stale_callback_tests;
#[cfg(test)]
#[path = "session-ticket-tests.rs"]
mod session_ticket_tests;
