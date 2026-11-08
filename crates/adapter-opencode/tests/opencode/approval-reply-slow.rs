use std::time::Duration;

use serde_json::json;

use crate::approval::{decide, wait_for_approval};
use crate::fake_opencode::{collect, fake_with, fast_timeouts};

#[tokio::test]
async fn a_slow_permission_reply_does_not_hold_up_a_stop() {
    let fake = fake_with("permission-turn", json!({"reply_delay": 1.5}));
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_approval(&mut handle).await;
    decide(&handle, false).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    handle.request_interrupt();
    tokio::time::sleep(Duration::from_millis(500)).await;

    assert_eq!(
        fake.calls("POST", "/api/session/ses_fake1/interrupt").len(),
        1,
        "the stop waited for the reply"
    );

    collect(&mut handle).await;
}
