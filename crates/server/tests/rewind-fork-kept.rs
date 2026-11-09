#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;

use support::bookmark::{block_id, chat_with_turns};
use support::rewind::fork;
use support::server::TestServer;

#[tokio::test]
async fn a_mid_chat_fork_asks_for_the_cut_with_the_kept_run_and_every_later_run() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let runs: Vec<_> = adapter.starts().iter().map(|start| start.run_id).collect();

    assert_eq!(
        fork(
            &client,
            chat,
            ConversationId::new_v7(),
            &block_id(commands[0])
        )
        .await
        .status,
        201
    );

    let asked = adapter.cuts.queries();

    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].kept_run, Some(runs[0]));
    assert_eq!(asked[0].drops_run, runs[1]);
    assert_eq!(asked[0].later_runs, vec![runs[1], runs[2]]);
    server.stop();
}
