#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use support::bookmark::{block_id, chat_with_turns};
use support::control::resume;
use support::flow::{page, send_new, wait_status};
use support::rewind::{rewind, shown};
use support::server::TestServer;

#[tokio::test]
async fn a_failed_visible_turn_cannot_preview_the_reply_of_a_hidden_run() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, _) = chat_with_turns(&client, 1).await;

    adapter.push_script(Script::new().session().end(TurnEndStatus::Failed, None));

    let failed = send_new(&client, chat, "no reply").await;

    wait_status(&client, chat, failed, CommandStatus::Failed).await;
    assert_eq!(resume(&client, chat).await, 200);

    let hidden = send_new(&client, chat, "hidden prompt").await;

    wait_status(&client, chat, hidden, CommandStatus::Completed).await;

    let before = page(&client, chat).await;
    let ordinal = |command| {
        before
            .blocks
            .iter()
            .find(|block| block.block_id.0 == block_id(command))
            .unwrap()
            .ordinal
    };
    let expected = shown(&client, chat).await;

    assert_eq!(
        rewind(
            &client,
            chat,
            CommandId::new_v7(),
            &block_id(hidden),
            expected,
            None
        )
        .await
        .status,
        200
    );

    let preview = client
        .get(&format!(
            "/v1/conversations/{chat}/turns/{}/preview",
            ordinal(failed)
        ))
        .await;
    let folded = client
        .get(&format!(
            "/v1/conversations/{chat}/turns/{}/preview",
            ordinal(hidden)
        ))
        .await;

    assert_eq!(preview.status, 200, "{}", preview.body);
    assert_eq!(preview.value()["reply"], serde_json::Value::Null);
    assert_eq!(
        folded.status, 404,
        "hidden prompts have no timeline preview"
    );
    server.stop();
}
