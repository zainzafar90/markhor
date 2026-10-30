use markhor_contract::usage::{TokenCounts, UsageCompleteness, UsageScope};

use super::turn_usage;
use crate::wire::{Frame, ResultFrame, parse_frame};

fn result(json: &str) -> ResultFrame {
    match parse_frame(json).unwrap() {
        Frame::Result(result) => result,
        _ => panic!("not a result"),
    }
}

const MAIN: &str = r#""usage":{"input_tokens":4,"cache_creation_input_tokens":420,
    "cache_read_input_tokens":900,"output_tokens":5,
    "cache_creation":{"ephemeral_1h_input_tokens":400,"ephemeral_5m_input_tokens":20}}"#;

fn counts(input: u64, read: u64, write: u64, output: u64, cost: f64) -> TokenCounts {
    TokenCounts {
        uncached_input_tokens: input,
        cache_read_tokens: Some(read),
        cache_write_tokens: Some(write),
        cache_write_5m_tokens: None,
        cache_write_1h_tokens: None,
        output_tokens: output,
        reported_cost_usd: Some(cost),
    }
}

#[test]
fn resumed_turn_takes_its_own_calls_not_the_running_total() {
    let frame = format!(
        r#"{{"type":"result",{MAIN},
        "modelUsage":{{"claude-opus-5-5":{{"inputTokens":104,"outputTokens":55,
            "cacheReadInputTokens":9900,"cacheCreationInputTokens":4420,"costUSD":1.5}}}},
        "model_usage_since_last_result":{{"claude-opus-5-5":{{"inputTokens":4,
            "outputTokens":5,"cacheReadInputTokens":900,"cacheCreationInputTokens":420,
            "costUSD":0.25}}}}}}"#
    );
    let usage = turn_usage(&result(&frame), false);
    let run = TokenCounts {
        cache_write_5m_tokens: Some(20),
        cache_write_1h_tokens: Some(400),
        ..counts(4, 900, 420, 5, 0.25)
    };

    assert_eq!(usage.scope, UsageScope::Tree);
    assert_eq!(usage.completeness, UsageCompleteness::Complete);
    assert_eq!(usage.run, Some(run));
    assert_eq!(usage.session, Some(counts(104, 9900, 4420, 55, 1.5)));
    assert_eq!(usage.models.len(), 1);
    assert_eq!(usage.models[0].run, Some(counts(4, 900, 420, 5, 0.25)));
}

#[test]
fn children_writes_drop_the_split_and_running_children_are_unknown() {
    let frame = format!(
        r#"{{"type":"result",{MAIN},
        "modelUsage":{{"opus":{{"inputTokens":10,"outputTokens":9,"cacheReadInputTokens":1000,
            "cacheCreationInputTokens":500,"costUSD":0.5}},
          "haiku":{{"inputTokens":3,"outputTokens":2,"cacheReadInputTokens":0,
            "cacheCreationInputTokens":80,"costUSD":0.01}}}},
        "model_usage_since_last_result":{{"haiku":{{"inputTokens":3,"outputTokens":2,
            "cacheReadInputTokens":0,"cacheCreationInputTokens":80,"costUSD":0.01}}}},
        "subagent_stats":{{"spawned":2,"completed":1,"failed":0,
            "killed":{{"parent":0,"user":0,"system":0}}}}}}"#
    );
    let usage = turn_usage(&result(&frame), true);
    let run = usage.run.unwrap();

    assert_eq!(usage.completeness, UsageCompleteness::ChildrenUnknown);
    assert_eq!(run.cache_write_tokens, Some(80));
    assert_eq!(run.cache_write_5m_tokens, None);
    assert_eq!(usage.models[1].model, "opus");
    assert_eq!(usage.models[1].run, Some(counts(0, 0, 0, 0, 0.0)));
}

#[test]
fn without_since_the_run_is_left_to_the_server() {
    let frame = format!(
        r#"{{"type":"result",{MAIN},"modelUsage":{{"opus":{{"inputTokens":4,"outputTokens":5,
            "cacheReadInputTokens":900,"cacheCreationInputTokens":420,"costUSD":0.25}}}}}}"#
    );
    let usage = turn_usage(&result(&frame), false);

    assert_eq!(usage.run, None);
    assert_eq!(usage.session, Some(counts(4, 900, 420, 5, 0.25)));
}

#[test]
fn main_loop_only_frames_are_self_scoped() {
    let usage = turn_usage(
        &result(r#"{"type":"result","usage":{"input_tokens":3}}"#),
        true,
    );

    assert_eq!(usage.scope, UsageScope::SelfOnly);
    assert_eq!(usage.completeness, UsageCompleteness::ChildrenUnknown);
    assert_eq!(usage.run.unwrap().cache_read_tokens, None);
    assert_eq!(usage.session, None);
}
