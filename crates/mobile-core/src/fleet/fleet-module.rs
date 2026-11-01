#[path = "fleet-core.rs"]
pub mod fleet_core;
#[path = "fleet-core-tests.rs"]
#[cfg(test)]
mod fleet_core_tests;
#[path = "fleet-kit.rs"]
#[cfg(test)]
pub mod fleet_kit;
#[path = "fleet-names.rs"]
pub mod fleet_names;
#[path = "fleet-pair.rs"]
pub mod fleet_pair;
#[path = "fleet-pair-tests.rs"]
#[cfg(test)]
mod fleet_pair_tests;
#[path = "fleet-slot.rs"]
pub mod fleet_slot;
#[path = "fleet-slot-tests.rs"]
#[cfg(test)]
mod fleet_slot_tests;
