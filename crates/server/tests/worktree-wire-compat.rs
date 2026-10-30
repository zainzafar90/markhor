#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use serde_json::json;

use support::server::TestServer;
use support::sse::SseStream;
use support::workspace::{home, make_repo, open_project, worktree_chat};

#[tokio::test]
async fn legacy_stream_skips_folder_events_and_modern_stream_receives_them() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, _) = worktree_chat(&client, project).await;
    let head = client.get("/v1/environment").await.value()["seq"]
        .as_u64()
        .unwrap();
    let path = format!("/v1/events?after={head}");
    let mut legacy = SseStream::open(&client, &path, None).await;
    let mut modern = SseStream::open_headers(&client, &path, &[("X-Markhor-Worktrees", "1")]).await;
    let moved = client
        .post(
            &format!("/v1/conversations/{chat}/move-to-local"),
            &json!({}),
        )
        .await;

    assert_eq!(moved.status, 200, "{}", moved.body);

    let title = client
        .post(
            &format!("/v1/conversations/{chat}/title"),
            &json!({"title": "after move"}),
        )
        .await;

    assert_eq!(title.status, 200, "{}", title.body);

    let seq = client.get("/v1/environment").await.value()["seq"]
        .as_u64()
        .unwrap();
    let old = legacy.events_until(seq, Duration::from_secs(3)).await;
    let new = modern.events_until(seq, Duration::from_secs(3)).await;

    assert!(!old.iter().any(|event| matches!(
        event.event,
        markhor_contract::event::Event::ConversationFolderChanged(_)
    )));
    assert!(new.iter().any(|event| matches!(
        event.event,
        markhor_contract::event::Event::ConversationFolderChanged(_)
    )));
    assert_eq!(old.last().unwrap().seq, seq);
}

#[tokio::test]
async fn a_legacy_one_shot_list_returns_real_counts_without_polling() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (_, created) = worktree_chat(&client, project).await;

    std::fs::write(
        std::path::Path::new(created["cwd"].as_str().unwrap()).join("dirty"),
        "work",
    )
    .unwrap();

    let list = client
        .get(&format!("/v1/worktrees?project_id={project}"))
        .await;

    assert_eq!(list.status, 200);
    assert_eq!(list.value()["worktrees"][0]["uncommitted"], 1);
    assert_eq!(list.value()["worktrees"][0]["unpushed"], 0);
}
