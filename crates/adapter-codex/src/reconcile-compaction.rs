use markhor_contract::reconcile::Reconciled;
use serde_json::Value;

use super::{items, legacy, started_at, unknown, verdict};
use crate::wire::text_at;

/* compaction sends no user message to match */
pub fn since(turns: &[Value], dispatched: i64, timestamp: &str) -> Reconciled {
    let fractional = timestamp
        .get(19..)
        .and_then(|rest| rest.strip_prefix('.'))
        .is_some_and(|rest| {
            rest.bytes()
                .take_while(u8::is_ascii_digit)
                .any(|byte| byte != b'0')
        });
    let cutoff = dispatched + i64::from(fractional);
    let compacted: Vec<&Value> = turns
        .iter()
        .filter(|turn| {
            legacy(turn)
                && started_at(turn).is_some_and(|at| at >= cutoff)
                && items(turn).all(|item| text_at(item, "/type") != "userMessage")
                && items(turn).any(|item| text_at(item, "/type") == "contextCompaction")
        })
        .collect();

    match compacted.as_slice() {
        [turn] => verdict(turn, "", ""),
        [] => unknown("no compaction recorded after dispatch"),
        _ => unknown("multiple compactions recorded after dispatch"),
    }
}
