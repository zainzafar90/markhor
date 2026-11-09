use std::path::PathBuf;

use crate::agent_process::{ClaudeProcess, settled_stderr};
use crate::drive::{Driver, Outcome};
use crate::normalize::Stop;

/* the CLI's words for a missing transcript */
const LOST: &str = "No conversation found";

/* what a fresh cold spawn needs */
#[derive(Debug, Clone)]
pub struct Respawn {
    pub binary: PathBuf,
    pub config_root: Option<PathBuf>,
}

/* resume target missing, reported before init */
pub async fn lost_session(outcome: &Outcome, driver: &Driver, process: &mut ClaudeProcess) -> bool {
    if driver.normalizer.saw_init() || driver.facts.interrupted {
        return false;
    }

    match outcome {
        Outcome::Stopped(Stop::Result(end)) => end.error.as_deref().is_some_and(names_lost),
        Outcome::NoResult(None) => {
            let drain = process.stderr_drain.take();
            let grace = driver.timeouts.kill_grace;
            let tail = settled_stderr(&process.stderr, drain, grace).await;

            tail.text().as_deref().is_some_and(names_lost)
        }
        _ => false,
    }
}

fn names_lost(text: &str) -> bool {
    text.contains(LOST)
}
