/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/testkit/fixtures/simple/pi_transcript.ndjson */
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};

use crate::fake_pi::{collect, ended, fake, fast_timeouts};

#[tokio::test]
async fn a_real_turn_keeps_system_text_out_and_reads_nested_usage() {
    let fake = fake("turn", "../t3/real-turn.jsonl");
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request(false, None));
    let events = collect(&mut handle).await;
    let text: String = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::TextDelta(delta) => Some(delta.as_str()),
            _ => None,
        })
        .collect();
    let usage = events
        .iter()
        .find_map(|event| match event {
            AdapterEvent::Usage(usage) => Some(usage.clone()),
            _ => None,
        })
        .unwrap();
    let run = usage.run.unwrap();

    assert_eq!(text, "fixture simple ok");
    assert_eq!(run.uncached_input_tokens, 1786);
    assert_eq!(run.output_tokens, 28);
    assert_eq!(
        usage.models[0].model,
        "openrouter/deepseek/deepseek-v4-flash"
    );
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
