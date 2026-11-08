use serde_json::json;

use crate::approval::{REPLY, assert_completed, calls_eventually, decide, wait_for_approval};
use crate::fake_opencode::{collect, fake_with, fast_timeouts};

#[tokio::test]
async fn a_permission_reply_that_hits_a_locked_database_is_sent_again() {
    let fake = fake_with("permission-turn", json!({"reply_fail_once": ["per_1"]}));
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_approval(&mut handle).await;
    decide(&handle, true).await;

    let events = collect(&mut handle).await;

    assert_completed(&events);
    assert_eq!(calls_eventually(&fake, "POST", REPLY, 2).await.len(), 2);
}
