#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter, RECONCILE_DIRECTIVE, Script};
use markhor_contract::command::CommandStatus;

use support::flow::{WAIT, create_conversation, journal, of_type, send_new, wait_status};
use support::server::TestServer;

#[tokio::test]
async fn recovery_is_told_the_text_the_chat_already_shows() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().text("Already shown").hang());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let prompt = format!("{RECONCILE_DIRECTIVE}completed:the rest] work");
    let command = send_new(&client, chat, &prompt).await;
    let deadline = Instant::now() + WAIT;

    while of_type(&journal(&client).await, "run.text").is_empty() {
        assert!(Instant::now() < deadline, "no text before the crash");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    server.crash();

    let server = TestServer::start(dir.path(), adapter.clone());

    wait_status(&server.client(), chat, command, CommandStatus::Completed).await;
    assert_eq!(adapter.reconciles()[0].shown_text, "Already shown");
}
