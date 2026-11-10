#[path = "maintenance-cli.rs"]
pub mod cli;
#[path = "maintenance-compact.rs"]
pub mod compact;
#[cfg(test)]
#[path = "maintenance-compact-tests.rs"]
mod compact_tests;
#[path = "maintenance-disk.rs"]
pub mod disk;
#[path = "maintenance-doctor.rs"]
pub mod doctor;
#[path = "maintenance-doctor-check.rs"]
pub mod doctor_check;
#[path = "maintenance-doctor-data.rs"]
pub mod doctor_data;
#[path = "maintenance-doctor-reclaim.rs"]
pub mod doctor_reclaim;
#[cfg(test)]
#[path = "maintenance-doctor-tests.rs"]
mod doctor_tests;
#[path = "maintenance-doctor-tools.rs"]
pub mod doctor_tools;
#[path = "maintenance-list.rs"]
pub mod list;
#[path = "maintenance-list-text.rs"]
pub mod list_text;
#[path = "maintenance-listen.rs"]
pub mod listen;
#[path = "maintenance-schedules.rs"]
pub mod schedules;
#[path = "maintenance-scripts.rs"]
pub mod scripts;
#[path = "maintenance-service.rs"]
pub mod service;
#[path = "maintenance-service-plan.rs"]
pub mod service_plan;
#[path = "maintenance-service-run.rs"]
pub mod service_run;
#[path = "maintenance-service-status.rs"]
pub mod service_status;
#[cfg(test)]
#[path = "maintenance-service-tests.rs"]
mod service_tests;
#[path = "maintenance-service-uninstall.rs"]
pub mod service_uninstall;
#[cfg(test)]
#[path = "maintenance-service-uninstall-tests.rs"]
mod service_uninstall_tests;
#[path = "maintenance-show.rs"]
pub mod show;
#[path = "maintenance-show-text.rs"]
pub mod show_text;
#[path = "maintenance-status.rs"]
pub mod status;
#[cfg(test)]
#[path = "maintenance-status-tests.rs"]
mod status_tests;
#[path = "maintenance-status-text.rs"]
pub mod status_text;
#[path = "maintenance-sync-path.rs"]
pub mod sync_path;
