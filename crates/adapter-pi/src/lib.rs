#[path = "pi-adapter.rs"]
mod adapter;
#[path = "pi-boot.rs"]
mod boot;
#[path = "pi-boundary.rs"]
mod boundary;
#[path = "command-list.rs"]
mod command_list;
#[path = "context-window.rs"]
mod context_window;
#[path = "control-args.rs"]
mod control_args;
#[path = "pi-dialog.rs"]
mod dialog;
#[cfg(test)]
#[path = "dialog-tests.rs"]
mod dialog_tests;
#[path = "dialog-timeout.rs"]
mod dialog_timeout;
#[path = "pi-drive.rs"]
mod drive;
#[path = "drive-dialog.rs"]
mod drive_dialog;
#[path = "drive-settle.rs"]
mod drive_settle;
#[path = "drive-state.rs"]
mod drive_state;
#[path = "drive-steer.rs"]
mod drive_steer;
#[path = "pi-ending.rs"]
mod ending;
#[path = "pi-extension.rs"]
mod extension;
#[path = "failure-class.rs"]
mod failure_class;
#[path = "pi-frames.rs"]
mod frames;
#[path = "pi-group.rs"]
mod group;
#[path = "pi-history.rs"]
mod history;
#[path = "pi-interrupt.rs"]
mod interrupt;
#[path = "pi-launch.rs"]
mod launch;
#[path = "leader-exit.rs"]
mod leader_exit;
#[path = "model-list.rs"]
mod model_list;
#[path = "pi-normalize.rs"]
mod normalize;
#[cfg(test)]
#[path = "normalize-clamp-tests.rs"]
mod normalize_clamp_tests;
#[cfg(test)]
#[path = "normalize-tests.rs"]
mod normalize_tests;
#[path = "pi-outbox.rs"]
mod outbox;
#[path = "pi-owner.rs"]
mod owner;
#[path = "parked-pi.rs"]
mod parked_pi;
#[path = "pi-tool-normalize.rs"]
mod pi_tool_normalize;
#[path = "pi-version.rs"]
mod pi_version;
#[path = "prompt-images.rs"]
mod prompt_images;
#[path = "prompt-match.rs"]
mod prompt_match;
#[path = "pi-reconcile.rs"]
mod reconcile;
#[path = "pi-reference.rs"]
mod reference;
#[path = "reference-path.rs"]
mod reference_path;
#[path = "reference-resolve.rs"]
mod reference_resolve;
#[cfg(test)]
#[path = "reference-tests.rs"]
mod reference_tests;
#[path = "reference-url.rs"]
mod reference_url;
#[path = "pi-retry.rs"]
mod retry;
#[path = "session-file.rs"]
mod session_file;
#[path = "session-state.rs"]
mod session_state;
#[path = "stderr-drain.rs"]
mod stderr_drain;
#[path = "pi-stdin.rs"]
mod stdin;
#[path = "steer-queue.rs"]
mod steer_queue;
#[path = "pi-timeouts.rs"]
mod timeouts;
#[path = "pi-turn.rs"]
mod turn;
#[path = "pi-usage.rs"]
mod usage;
#[path = "pi-verdict.rs"]
mod verdict;
#[cfg(test)]
#[path = "verdict-tests.rs"]
mod verdict_tests;
#[path = "warm-pi.rs"]
mod warm_pi;
#[path = "pi-watchdog.rs"]
mod watchdog;
#[path = "pi-wire.rs"]
mod wire;

pub use adapter::{PiAdapter, Timeouts};
pub use launch::BINARY_ENV;
pub use owner::ProcessOwner;
pub use pi_version::{MIN_PI as MINIMUM_VERSION, UPGRADE as UPGRADE_HINT};
pub use session_file::{AGENT_DIR_ENV, PiDirs, SESSION_DIR_ENV};
