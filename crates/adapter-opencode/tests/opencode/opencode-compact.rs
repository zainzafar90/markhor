use markhor_contract::adapter::{AdapterEvent, TurnEndStatus, TurnRequest};
use markhor_contract::context_window::{COMPACT_COMMAND, Compaction};
use markhor_contract::ids::NativeSessionId;
use markhor_contract::run_end::{NoticeKind, RunNotice};
use serde_json::json;

use crate::fake_opencode::{collect, ended, fake, fast_timeouts};

#[tokio::test]
async fn compact_posts_opencode_compaction_queued_and_never_a_prompt_nor_a_summed_before() {
    let fake = fake("compact-turn");
    let request = TurnRequest {
        text: COMPACT_COMMAND.to_owned(),
        images: Vec::new(),
        native_session_id: NativeSessionId("ses_existing1".into()),
        resume: true,
        ..fake.request()
    };

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let compacts = fake.calls("POST", "/api/session/ses_existing1/compact");

    assert_eq!(compacts.len(), 1);
    assert_eq!(compacts[0]["body"], json!({ "delivery": "queue" }));
    assert!(
        fake.calls("POST", "/api/session/ses_existing1/prompt")
            .is_empty()
    );
    assert!(events.contains(&AdapterEvent::Compacted(Compaction {
        before_tokens: None,
        after_tokens: None,
    })));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::Context(_)))
    );
    assert_eq!(
        ended(&events),
        &AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
}

#[tokio::test]
async fn a_compaction_that_ends_while_the_stream_is_down_recovers_by_its_native_id() {
    let fake = fake("compact-drop-turn");
    let request = TurnRequest {
        text: COMPACT_COMMAND.to_owned(),
        images: Vec::new(),
        native_session_id: NativeSessionId("ses_existing1".into()),
        resume: true,
        ..fake.request()
    };

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let compactions = events
        .iter()
        .filter(|event| matches!(event, AdapterEvent::Compacted(_)))
        .count();

    assert_eq!(compactions, 1);
    assert_eq!(
        ended(&events),
        &AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            error: None,
        }
    );
    assert_eq!(
        fake.calls("POST", "/api/session/ses_existing1/compact")
            .len(),
        1
    );
}

#[tokio::test]
async fn a_failed_compaction_is_told_to_the_person_and_is_not_a_compaction() {
    let fake = fake("compact-failed-turn");
    let request = TurnRequest {
        text: COMPACT_COMMAND.to_owned(),
        images: Vec::new(),
        native_session_id: NativeSessionId("ses_existing1".into()),
        resume: true,
        ..fake.request()
    };

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let notices: Vec<&RunNotice> = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::Notice(notice) => Some(notice),
            _ => None,
        })
        .collect();

    assert_eq!(notices.len(), 1, "{events:?}");
    assert_eq!(notices[0].kind, NoticeKind::CompactionFailed);
    assert!(notices[0].text.contains("summary model refused"));
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, AdapterEvent::Compacted(_)))
    );
}
