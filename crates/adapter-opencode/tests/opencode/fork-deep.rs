/* ported from T3 Code (MIT): packages/provider-opencode/src/server/v2/adapter.ts */
use markhor_contract::adapter::{AdapterEvent, SessionCut, TurnEndStatus};
use markhor_contract::ids::NativeSessionId;

use crate::fake_opencode::{collect, ended, fake, fast_timeouts};

#[tokio::test]
async fn a_pin_past_ten_thousand_messages_still_forks_after_it() {
    let fake = fake("fork-deep");
    let mut request = fake.request();

    request.resume = true;
    request.native_session_id = NativeSessionId("ses_existing1".into());
    request.cut = Some(SessionCut {
        drops_run: None,
        keep_until: Some("msg_pin".into()),
        new_session_id: NativeSessionId("ignored".into()),
        single: false,
    });

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let forks = fake.calls("POST", "/api/session/ses_existing1/fork");

    assert_eq!(forks.len(), 1);
    assert_eq!(forks[0]["body"]["before"], "msg_next");
    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Completed,
            ..
        }
    ));
}
