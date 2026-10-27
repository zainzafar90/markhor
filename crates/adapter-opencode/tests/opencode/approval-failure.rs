use std::time::Duration;

use serde_json::json;
use zenro_contract::adapter::{AdapterEvent, TurnEndStatus};

use crate::approval::{decide, wait_for_approval};
use crate::fake_opencode::{collect, ended, fake_with, fast_timeouts};
use crate::steer::steer;

const PROMPT: &str = "/api/session/ses_fake1/prompt";

/* opencode refuses the denial: it may still be waiting on the permission */
#[tokio::test]
async fn a_refused_denial_ends_the_turn_unknown_and_the_steer_is_never_posted() {
    let fake = fake_with("permission-turn", json!({"reply_failure": true}));
    let (_adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    wait_for_approval(&mut handle).await;
    decide(&handle, false).await;
    handle.steers.send(steer("after the denial")).await.unwrap();

    let events = tokio::time::timeout(Duration::from_secs(10), collect(&mut handle))
        .await
        .expect("the turn hung on a permission it never settled");

    assert!(matches!(
        ended(&events),
        AdapterEvent::Ended {
            status: TurnEndStatus::Unknown,
            error: Some(_),
        }
    ));
    assert_eq!(
        fake.calls("POST", PROMPT).len(),
        1,
        "only the opening prompt: the steer waited"
    );
}
