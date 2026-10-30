use markhor_contract::adapter::AdapterEvent;
use markhor_contract::context_window::{Compaction, ContextFill};
use serde_json::json;

use super::{compaction, stats_fill};
use crate::normalize::Normalizer;

#[test]
fn stats_give_the_fill_and_window_pi_shows_in_its_footer() {
    let stats =
        json!({ "contextUsage": { "tokens": 60000, "contextWindow": 200000, "percent": 30 } });

    assert_eq!(
        stats_fill(&stats),
        Some(ContextFill {
            used_tokens: 60_000,
            window_tokens: Some(200_000),
        })
    );
}

#[test]
fn null_tokens_after_a_compaction_or_no_model_stay_unknown() {
    let compacted = json!({ "contextUsage": { "tokens": null, "contextWindow": 200000 } });

    assert_eq!(stats_fill(&compacted), None);
    assert_eq!(stats_fill(&json!({ "tokens": { "input": 1 } })), None);
}

#[test]
fn compaction_end_with_a_result_reports_before_and_estimated_after() {
    let mut normalizer = Normalizer::default();
    let ended = json!({ "type": "compaction_end", "reason": "threshold",
        "result": { "tokensBefore": 150000, "estimatedTokensAfter": 32000 }, "aborted": false });

    assert_eq!(
        normalizer.event("compaction_end", &ended),
        vec![AdapterEvent::Compacted(Compaction {
            before_tokens: Some(150_000),
            after_tokens: Some(32_000),
        })]
    );
    assert!(normalizer.compacted);
}

#[test]
fn an_aborted_or_failed_compaction_reports_nothing() {
    let mut normalizer = Normalizer::default();
    let aborted = json!({ "type": "compaction_end", "aborted": true });

    assert!(normalizer.event("compaction_end", &aborted).is_empty());
    assert!(!normalizer.compacted);
    assert_eq!(
        compaction(&json!({})),
        AdapterEvent::Compacted(Compaction {
            before_tokens: None,
            after_tokens: None,
        })
    );
}
