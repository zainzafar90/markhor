use std::time::Duration;

use crate::fake_claude::{collect, ended, fake, fast_timeouts};
use markhor_adapter_claude::Timeouts;
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::NoticeKind;

#[tokio::test]
async fn retry_frames_show_a_notice_and_do_not_reset_the_silence_timer() {
    let fake = fake("replay", "api-retry-turn.jsonl");
    let timeouts = Timeouts {
        silence: Duration::from_millis(1500),
        ..fast_timeouts()
    };

    let (_adapter, mut handle) = fake.start(timeouts, fake.request(false, None));
    let events = collect(&mut handle).await;

    let notices: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            AdapterEvent::Notice(notice) if notice.kind == NoticeKind::Retrying => {
                Some(notice.text.clone())
            }
            _ => None,
        })
        .collect();

    assert_eq!(notices, vec!["Retrying the request, attempt 1 of 10"]);
    assert_eq!(
        *ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Failed,
            error: Some("no output for 1.5s".into()),
        }
    );
}
