#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::browse::BrowsePage;
use markhor_contract::git::{DiffReply, PublishReply};
use markhor_contract::project::{ProjectList, ProjectReply};
use markhor_contract::reply::ErrorReply;
use markhor_contract::worktree::{RemoveWorktreeReply, WorktreeList};
use markhor_contract::write::{ArchiveReply, ConversationCreatedReply, OkReply};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use support::client::HttpReply;
use support::fixture::fixture;
use support::server::TestServer;
use support::workspace::{home, open_project, worktree_chat};
use support::workspace_flow::workspace_flow;

/* same keys at every level; first array row */
fn assert_shape(emitted: &Value, golden: &Value, at: &str) {
    match (emitted, golden) {
        (Value::Object(left), Value::Object(right)) => {
            let mut keys: Vec<_> = left.keys().collect();
            let mut expected: Vec<_> = right.keys().collect();

            keys.sort();
            expected.sort();
            assert_eq!(keys, expected, "keys at {at}");

            for key in keys {
                assert_shape(&left[key], &right[key], &format!("{at}/{key}"));
            }
        }
        (Value::Array(left), Value::Array(right)) => {
            if let (Some(left), Some(right)) = (left.first(), right.first()) {
                assert_shape(left, right, &format!("{at}/0"));
            }
        }
        _ => {}
    }
}

fn check<T: DeserializeOwned>(reply: &HttpReply, name: &str) {
    reply.json::<T>();
    assert_shape(&reply.value(), &fixture(name), name);
}

#[tokio::test]
async fn every_workspace_reply_matches_its_golden_shape() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let home = home(&server);
    let flow = workspace_flow(&client, &home).await;
    let update = format!("/v1/projects/{}/update", flow.project);

    check::<ProjectReply>(
        &client.post(&update, &json!({ "name": "Site" })).await,
        "reply-project",
    );

    check::<ProjectList>(&client.get("/v1/projects").await, "project-list");
    check::<BrowsePage>(&client.get("/v1/browse").await, "browse-page");
    serde_json::from_value::<PublishReply>(flow.published.clone()).unwrap();
    assert_shape(&flow.published, &fixture("reply-publish"), "reply-publish");

    let (chat, created) = worktree_chat(&client, flow.project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap()).to_path_buf();

    assert_shape(&created, &fixture("conversation-created-reply"), "created");
    std::fs::write(folder.join("README.md"), "changed\n").unwrap();
    std::fs::create_dir_all(flow.repo.join(".markhor-worktrees/old-experiment")).unwrap();

    check::<DiffReply>(
        &client.get(&format!("/v1/conversations/{chat}/diff")).await,
        "reply-diff",
    );

    let list = client
        .get(&format!("/v1/worktrees?project_id={}", flow.project))
        .await;

    check::<WorktreeList>(&list, "worktree-list");

    let worktree_id = list.value()["worktrees"][0]["worktree_id"]
        .as_str()
        .unwrap()
        .to_owned();

    let remove = format!("/v1/worktrees/{worktree_id}/remove");

    check::<RemoveWorktreeReply>(
        &client.post(&remove, &json!({})).await,
        "reply-worktree-kept",
    );

    let archive = format!("/v1/conversations/{chat}/archive");

    check::<ArchiveReply>(
        &client
            .post(&archive, &json!({ "remove_worktree": true }))
            .await,
        "reply-archive",
    );

    check::<ArchiveReply>(
        &client
            .post(&format!("/v1/conversations/{chat}/unarchive"), &json!({}))
            .await,
        "reply-unarchive",
    );

    std::fs::write(folder.join("README.md"), "hello\n").unwrap();

    check::<RemoveWorktreeReply>(
        &client.post(&remove, &json!({})).await,
        "reply-worktree-removed",
    );

    check::<ConversationCreatedReply>(
        &client
            .post(
                "/v1/conversations",
                &json!({ "conversation_id": chat, "project_id": flow.project, "mode": "worktree" }),
            )
            .await,
        "conversation-created-reply",
    );

    check::<markhor_contract::block::ConversationList>(
        &client.get("/v1/conversations").await,
        "conversation-list",
    );

    let outside = tempfile::tempdir().unwrap();

    let refused = client
        .post("/v1/projects/open", &json!({ "project_id": markhor_contract::ids::ProjectId::new_v7(), "path": outside.path() }))
        .await;

    let mut refused_value = refused.value();

    refused.json::<ErrorReply>();

    refused_value["environment_id"] =
        fixture("reply-error-path-outside-home")["environment_id"].clone();

    assert_eq!(refused_value, fixture("reply-error-path-outside-home"));

    let plain = home.join("plain");

    std::fs::create_dir_all(&plain).unwrap();

    let gone = open_project(&client, &plain).await;

    check::<OkReply>(
        &client
            .post(&format!("/v1/projects/{gone}/remove"), &json!({}))
            .await,
        "reply-ok",
    );
}
