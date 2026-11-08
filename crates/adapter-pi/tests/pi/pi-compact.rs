use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::context_window::{COMPACT_COMMAND, Compaction};

use crate::fake_pi::{collect, ended, fake, fast_timeouts};

#[tokio::test]
async fn compact_sends_pi_compact_reports_it_once_and_ends_on_the_stats() {
    let fake = fake("compact", "compact-turn.jsonl");
    let request = TurnRequest {
        text: COMPACT_COMMAND.to_owned(),
        images: Vec::new(),
        ..fake.request(false, None)
    };

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let kinds: Vec<String> = fake
        .sent()
        .iter()
        .map(|line| line["type"].as_str().unwrap().to_owned())
        .collect();
    let compactions: Vec<&AdapterEvent> = events
        .iter()
        .filter(|event| matches!(event, AdapterEvent::Compacted(_)))
        .collect();

    assert_eq!(kinds, ["get_state", "compact", "get_session_stats"]);
    assert_eq!(
        compactions,
        [&AdapterEvent::Compacted(Compaction {
            before_tokens: Some(150_000),
            after_tokens: Some(32_000),
        })]
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::Context(_))),
        "pi reports no fill until the next reply"
    );
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
