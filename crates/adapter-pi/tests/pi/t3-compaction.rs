/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/testkit/fixtures/pi_compaction/pi_transcript.ndjson */
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::context_window::{COMPACT_COMMAND, Compaction};

use crate::fake_pi::{collect, ended, fake, fast_timeouts};

async fn compact(frames: &str) -> Vec<AdapterEvent> {
    let fake = fake("compact", frames);
    let request = TurnRequest {
        text: COMPACT_COMMAND.to_owned(),
        images: Vec::new(),
        ..fake.request(false, None)
    };
    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await
}

#[tokio::test]
async fn pi_refusing_a_too_small_session_fails_the_compact_without_a_report() {
    let events = compact("../t3/compact-too-small.jsonl").await;

    assert!(
        matches!(
            ended(&events),
            AdapterEvent::Ended { status: TurnEndStatus::Failed, error: Some(error) }
                if error.contains("Nothing to compact (session too small)")
        ),
        "{events:?}"
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::Compacted(_)))
    );
}

#[tokio::test]
async fn a_recorded_compaction_reports_once_and_the_null_fill_stays_unknown() {
    let events = compact("../t3/compact-real.jsonl").await;
    let compactions: Vec<&AdapterEvent> = events
        .iter()
        .filter(|event| matches!(event, AdapterEvent::Compacted(_)))
        .collect();

    assert_eq!(
        compactions,
        [&AdapterEvent::Compacted(Compaction {
            before_tokens: Some(1901),
            after_tokens: Some(1890),
        })]
    );
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::Context(_)))
    );
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}
