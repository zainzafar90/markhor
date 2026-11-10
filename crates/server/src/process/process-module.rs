#[cfg(target_os = "macos")]
#[path = "process-bsd-info.rs"]
pub mod bsd_info;
#[cfg(target_os = "linux")]
#[path = "process-group-live.rs"]
mod group_live;
#[path = "process-group-run.rs"]
pub mod group_run;
#[path = "process-lease-sweep.rs"]
mod lease_sweep;
#[path = "process-leftovers.rs"]
pub mod leftovers;
#[path = "process-leftovers-log.rs"]
mod leftovers_log;
#[path = "process-marker.rs"]
pub mod marker;
#[path = "process-own.rs"]
pub mod own;
#[path = "process-owned.rs"]
pub mod owned;
#[path = "process-record.rs"]
pub mod record;
#[path = "process-replacement.rs"]
pub mod replacement;
#[path = "process-shared.rs"]
pub mod shared;
#[path = "process-spawn-attempt.rs"]
pub mod spawn_attempt;
#[path = "process-stop.rs"]
pub mod stop;
