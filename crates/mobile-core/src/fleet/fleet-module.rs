#[path = "fleet-background.rs"]
pub mod fleet_background;
#[path = "fleet-background-hung-tests.rs"]
#[cfg(test)]
mod fleet_background_hung_tests;
#[path = "fleet-background-kit.rs"]
#[cfg(test)]
pub mod fleet_background_kit;
#[path = "fleet-background-tests.rs"]
#[cfg(test)]
mod fleet_background_tests;
#[path = "fleet-clear-unreadable.rs"]
mod fleet_clear_unreadable;
#[path = "fleet-clear-unreadable-tests.rs"]
#[cfg(test)]
mod fleet_clear_unreadable_tests;
#[path = "fleet-core.rs"]
pub mod fleet_core;
#[path = "fleet-core-keychain-tests.rs"]
#[cfg(test)]
mod fleet_core_keychain_tests;
#[path = "fleet-core-names-tests.rs"]
#[cfg(test)]
mod fleet_core_names_tests;
#[path = "fleet-core-tests.rs"]
#[cfg(test)]
mod fleet_core_tests;
#[path = "fleet-demo.rs"]
pub mod fleet_demo;
#[path = "fleet-kit.rs"]
#[cfg(test)]
pub mod fleet_kit;
#[path = "fleet-merge.rs"]
pub mod fleet_merge;
#[path = "fleet-merge-kit.rs"]
#[cfg(test)]
pub mod fleet_merge_kit;
#[path = "fleet-merge-state-tests.rs"]
#[cfg(test)]
mod fleet_merge_state_tests;
#[path = "fleet-merge-tests.rs"]
#[cfg(test)]
mod fleet_merge_tests;
#[path = "fleet-merge-usage.rs"]
pub mod fleet_merge_usage;
#[path = "fleet-names.rs"]
pub mod fleet_names;
#[path = "fleet-pair.rs"]
pub mod fleet_pair;
#[path = "fleet-pair-choice-tests.rs"]
#[cfg(test)]
mod fleet_pair_choice_tests;
#[path = "fleet-pair-claim-tests.rs"]
#[cfg(test)]
mod fleet_pair_claim_tests;
#[path = "fleet-pair-clean-tests.rs"]
#[cfg(test)]
mod fleet_pair_clean_tests;
#[path = "fleet-pair-first-tests.rs"]
#[cfg(test)]
mod fleet_pair_first_tests;
#[path = "fleet-pair-place.rs"]
mod fleet_pair_place;
#[path = "fleet-pair-tests.rs"]
#[cfg(test)]
mod fleet_pair_tests;
#[path = "fleet-pair-vault-tests.rs"]
#[cfg(test)]
mod fleet_pair_vault_tests;
#[path = "fleet-projects.rs"]
pub mod fleet_projects;
#[path = "fleet-servers.rs"]
pub mod fleet_servers;
#[path = "fleet-slot.rs"]
pub mod fleet_slot;
#[path = "fleet-slot-live.rs"]
pub mod fleet_slot_live;
#[path = "fleet-slot-retire-tests.rs"]
#[cfg(test)]
mod fleet_slot_retire_tests;
#[path = "fleet-slot-tests.rs"]
#[cfg(test)]
mod fleet_slot_tests;
#[path = "fleet-ticket-tests.rs"]
#[cfg(test)]
mod fleet_ticket_tests;
