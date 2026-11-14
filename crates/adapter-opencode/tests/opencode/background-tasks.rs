use markhor_contract::adapter::Adapter;
use markhor_contract::background_task::BackgroundTaskKind;
use serde_json::json;

use crate::fake_opencode::{FakeOpenCode, collect, fake, fake_with, fast_timeouts};

const ACTIVE: &str = "/api/session/active";
const CHILD: &str = "ses_fake1_child";

/* the turn's own busy check lands late */
async fn settled() {
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
}

fn child_fake(active: serde_json::Value) -> FakeOpenCode {
    fake_with("child-turn", json!({ "active_data": active }))
}

#[tokio::test]
async fn a_busy_child_after_the_turn_is_listed_with_one_request_per_tick() {
    let fake = child_fake(json!({ CHILD: { "type": "busy" } }));
    let request = fake.request();
    let chat = request.conversation_id;
    let (adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;
    settled().await;

    let before = fake.calls("GET", ACTIVE).len();
    let told = adapter.poll_background().await;
    let after = fake.calls("GET", ACTIVE).len();

    assert_eq!(after - before, 1);

    let [(told_chat, tasks)] = told.as_slice() else {
        panic!("one chat expected: {told:?}");
    };

    assert_eq!(*told_chat, chat);
    assert_eq!(
        (tasks[0].id.as_str(), tasks[0].kind),
        (CHILD, BackgroundTaskKind::Agent)
    );
}

#[tokio::test]
async fn a_finished_child_empties_the_list_and_the_chat_is_not_asked_again() {
    let fake = child_fake(json!({}));
    let request = fake.request();
    let chat = request.conversation_id;
    let (adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;
    settled().await;

    assert_eq!(adapter.poll_background().await, vec![(chat, Vec::new())]);

    let asked = fake.calls("GET", ACTIVE).len();

    assert!(adapter.poll_background().await.is_empty());
    assert_eq!(fake.calls("GET", ACTIVE).len(), asked);
}

#[tokio::test]
async fn a_chat_stopped_by_the_server_is_not_asked_about() {
    let fake = child_fake(json!({ CHILD: { "type": "busy" } }));
    let request = fake.request();
    let chat = request.conversation_id;
    let (adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;
    settled().await;
    adapter.forget_background(chat);

    let asked = fake.calls("GET", ACTIVE).len();

    assert!(adapter.poll_background().await.is_empty());
    assert_eq!(fake.calls("GET", ACTIVE).len(), asked);
}

#[tokio::test]
async fn a_turn_with_no_child_is_never_watched() {
    let fake = fake("text-turn");
    let (adapter, mut handle) = fake.start(fast_timeouts(), fake.request());

    collect(&mut handle).await;
    settled().await;

    let asked = fake.calls("GET", ACTIVE).len();

    assert!(adapter.poll_background().await.is_empty());
    assert_eq!(fake.calls("GET", ACTIVE).len(), asked);
}
