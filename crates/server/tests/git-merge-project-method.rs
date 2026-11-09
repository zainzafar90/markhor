#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::git_actions::{git_post, merge_body};
use support::merge_methods::{ALL, NO_REBASE, chat_with_open_pr, options, set_repo, setup};

async fn set_method(setup: &support::merge_methods::Setup, method: serde_json::Value) {
    let url = format!("/v1/projects/{}/merge-method", setup.world.project);
    let reply = setup
        .world
        .binary
        .client
        .post(&url, &json!({ "method": method }))
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["method"], method);
}

#[tokio::test]
async fn a_project_method_is_stored_and_read_back() {
    let setup = setup().await;
    let url = format!("/v1/projects/{}/merge-method", setup.world.project);
    let client = &setup.world.binary.client;

    assert_eq!(client.get(&url).await.value()["method"], json!(null));

    set_method(&setup, json!("rebase")).await;

    assert_eq!(client.get(&url).await.value()["method"], json!("rebase"));

    set_method(&setup, json!(null)).await;

    assert_eq!(client.get(&url).await.value()["method"], json!(null));
}

#[tokio::test]
async fn the_project_method_is_the_default_and_a_plain_merge_uses_it() {
    let setup = setup().await;
    let client = &setup.world.binary.client;
    let chat = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, ALL);

    assert_eq!(
        options(&setup.world, chat).await["default"],
        json!("squash")
    );

    set_method(&setup, json!("rebase")).await;

    assert_eq!(
        options(&setup.world, chat).await["default"],
        json!("rebase")
    );

    let pin = merge_body(client, chat, json!({})).await;
    let merged = git_post(client, chat, "merge", &pin).await;

    assert_eq!(merged.status, 200, "{}", merged.body);
    assert!(setup.world.gh.calls().contains("pr merge 7 --rebase"));
}

#[tokio::test]
async fn a_project_method_the_repo_forbids_falls_back_to_the_usual_default() {
    let setup = setup().await;
    let chat = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, NO_REBASE);
    set_method(&setup, json!("rebase")).await;

    assert_eq!(
        options(&setup.world, chat).await["default"],
        json!("squash")
    );
}
