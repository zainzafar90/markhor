#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};

use support::flow::create_conversation;
use support::schedule::{chat_target, create_task, every_body};
use support::server::TestServer;

const TASK: &str = "01920000-0000-7000-8000-00000000d001";

#[tokio::test]
async fn a_tab_from_before_the_operation_id_is_told_to_reload_and_nothing_runs() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;

    let old_tab = client
        .post(
            &format!("/v1/schedule/tasks/{TASK}/run-now"),
            &serde_json::json!({}),
        )
        .await;

    assert_eq!(old_tab.status, 400, "{}", old_tab.body);
    assert!(
        old_tab.body.contains("Reload this page"),
        "{}",
        old_tab.body
    );
    assert!(adapter.starts().is_empty());
}
