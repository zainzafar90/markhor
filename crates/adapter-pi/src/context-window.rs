use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::context_window::{Compaction, ContextFill};
use serde_json::{Value, json};
use tokio::time::Instant;

use crate::drive_state::{Driver, Outcome, Phase};
use crate::ending::TurnEnd;
use crate::frames::stopped;
use crate::wire::{PROMPT_ID, STATS_ID, command_line};

/* answered like a prompt, under its id */
pub fn compact_line() -> String {
    json!({ "id": PROMPT_ID, "type": "compact" }).to_string()
}

/* tokens is null right after a compaction */
pub fn stats_fill(stats: &Value) -> Option<ContextFill> {
    let usage = stats.get("contextUsage")?;

    Some(ContextFill {
        used_tokens: usage.get("tokens")?.as_u64()?,
        window_tokens: usage
            .get("contextWindow")
            .and_then(Value::as_u64)
            .filter(|window| *window > 0),
    })
}

/* after is pi's estimate over the rebuilt context */
pub fn compaction(result: &Value) -> AdapterEvent {
    let count = |key: &str| result.get(key).and_then(Value::as_u64);

    AdapterEvent::Compacted(Compaction {
        before_tokens: count("tokensBefore"),
        after_tokens: count("estimatedTokensAfter"),
    })
}

impl Driver {
    /* no run follows a compact; stats close the turn */
    pub fn on_compacted(&mut self, outcome: Result<Value, String>) -> Option<Outcome> {
        let result = match outcome {
            Ok(result) => result,
            Err(error) => {
                return stopped(TurnEnd::failed(format!("pi could not compact: {error}")));
            }
        };

        self.announce();

        if !self.normalizer.compacted {
            self.emit(vec![compaction(&result)]);
        }

        let status = match self.facts.interrupted {
            true => TurnEndStatus::Interrupted,
            false => TurnEndStatus::Completed,
        };

        self.settled = Some(TurnEnd::new(status, None));
        self.phase = Phase::Settling;
        self.settle_by = Instant::now() + self.timeouts.kill_grace;
        self.stdin.send(command_line(STATS_ID, "get_session_stats"));

        None
    }
}

#[cfg(test)]
#[path = "context-window-tests.rs"]
mod tests;
