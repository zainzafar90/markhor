#[path = "terminal-access.rs"]
pub mod access;
#[path = "terminal-config.rs"]
pub mod config;
#[path = "terminal-end.rs"]
pub mod end;
#[path = "terminal-env.rs"]
pub mod env;
#[path = "terminal-groups.rs"]
pub mod groups;
#[path = "terminal-idle-setting.rs"]
pub mod idle_setting;
#[path = "terminal-input-limit.rs"]
pub mod input_limit;
#[path = "terminal-input-log.rs"]
pub mod input_log;
#[path = "terminal-login.rs"]
pub mod login;
#[path = "terminal-open.rs"]
pub mod open;
#[path = "terminal-paths.rs"]
pub mod paths;
#[cfg(test)]
#[path = "terminal-process-cwd.rs"]
pub mod process_cwd;
#[path = "terminal-pty.rs"]
pub mod pty;
#[path = "terminal-pty-open.rs"]
mod pty_open;
#[path = "terminal-registry.rs"]
pub mod registry;
#[path = "terminal-registry-end.rs"]
mod registry_end;
#[path = "terminal-registry-live.rs"]
mod registry_live;
#[path = "terminal-registry-rules.rs"]
mod registry_rules;
#[path = "terminal-ring.rs"]
pub mod ring;
#[path = "terminal-session.rs"]
pub mod session;
#[path = "terminal-session-input.rs"]
pub mod session_input;
#[path = "terminal-session-size.rs"]
pub mod session_size;
#[path = "terminal-shared.rs"]
pub mod shared;
#[path = "terminal-shell.rs"]
pub mod shell;
#[path = "terminal-stream.rs"]
pub mod stream;
#[path = "terminal-sign-in.rs"]
pub mod sign_in;
#[path = "terminal-supervise.rs"]
pub mod supervise;
#[path = "terminal-track.rs"]
pub mod track;
#[path = "terminal-viewer-sizes.rs"]
mod viewer_sizes;

#[cfg(test)]
#[path = "terminal-registry-open-tests.rs"]
mod registry_open_tests;
#[cfg(test)]
#[path = "terminal-sweep-tests.rs"]
mod sweep_tests;

#[cfg(test)]
#[path = "terminal-supervise-tests.rs"]
mod supervise_tests;
#[cfg(test)]
#[path = "terminal-test-rig.rs"]
mod test_rig;
