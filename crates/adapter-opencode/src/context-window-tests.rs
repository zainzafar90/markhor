use markhor_contract::adapter::AdapterEvent;
use markhor_contract::context_window::{CompactTrigger, Compaction};
use serde_json::json;

use super::{step_fill, window_of};
use crate::normalize::Normalizer;
use crate::payload::Tokens;
use crate::wire::parse_frame;

fn tokens() -> Tokens {
    Tokens {
        input: 1_000,
        output: 200,
        reasoning: 50,
        cache: Some((40_000, 3_000)),
        cost: None,
    }
}

#[test]
fn a_step_fill_counts_cache_output_and_reasoning() {
    assert_eq!(step_fill(&tokens()), 44_250);
    assert_eq!(
        step_fill(&Tokens {
            cache: None,
            ..tokens()
        }),
        1_250
    );
}

#[test]
fn the_window_is_the_input_limit_else_the_context_limit() {
    let all = json!({ "data": [
        { "id": "muse", "providerID": "opencode", "limit": { "context": 400000, "input": 272000, "output": 128000 } },
        { "id": "base", "providerID": "opencode", "limit": { "context": 200000, "output": 32000 } },
        { "id": "zero", "providerID": "opencode", "limit": { "context": 0, "output": 1 } },
    ] });

    assert_eq!(window_of(&all, "opencode/muse"), Some(272_000));
    assert_eq!(window_of(&all, "opencode/base"), Some(200_000));
    assert_eq!(window_of(&all, "opencode/zero"), None);
    assert_eq!(window_of(&all, "anthropic/missing"), None);
}

#[test]
fn compaction_started_names_who_asked() {
    let mut normalizer = Normalizer::new("ses_1");
    let started = |reason: &str| {
        json!({ "id": "e1", "type": "session.compaction.started", "data": {
            "sessionID": "ses_1", "reason": reason, "recent": "" } })
    };

    let manual = normalizer
        .frame(parse_frame(&started("manual")).unwrap())
        .events;
    let auto = normalizer
        .frame(parse_frame(&started("auto")).unwrap())
        .events;

    assert_eq!(
        manual,
        vec![AdapterEvent::Compacting(CompactTrigger::Manual)]
    );
    assert_eq!(auto, vec![AdapterEvent::Compacting(CompactTrigger::Auto)]);
}

#[test]
fn compaction_ended_leaves_before_unset_since_summary_retries_sum_usage() {
    let mut normalizer = Normalizer::new("ses_1");
    let step = json!({ "id": "e1", "type": "session.step.ended", "data": {
        "sessionID": "ses_1", "assistantMessageID": "msg_a",
        "tokens": { "input": 10, "output": 2, "cache": { "read": 100, "write": 0 } } } });
    let ended = json!({ "id": "e2", "type": "session.compaction.ended", "data": {
        "sessionID": "ses_1", "reason": "manual", "text": "summary",
        "tokens": { "input": 110, "output": 30, "cache": { "read": 0, "write": 0 } } } });

    normalizer.frame(parse_frame(&step).unwrap());

    assert_eq!(normalizer.last_fill, Some(112));

    let events = normalizer.frame(parse_frame(&ended).unwrap()).events;

    assert_eq!(
        events,
        vec![AdapterEvent::Compacted(Compaction {
            before_tokens: None,
            after_tokens: None,
        })]
    );
    assert_eq!(normalizer.last_fill, None);
}
