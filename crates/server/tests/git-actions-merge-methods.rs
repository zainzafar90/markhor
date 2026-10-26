#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::git_actions::{git_post, merge_body};
use support::merge_methods::{
    ALL, NO_REBASE, NO_SQUASH, chat_with_open_pr, options, set_repo, setup,
};
use support::workspace::error_code;

#[tokio::test]
async fn the_menu_lists_only_the_methods_the_repo_allows_and_defaults_to_the_first() {
    let setup = setup().await;
    let chat = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, NO_SQUASH);

    let listed = options(&setup.world, chat).await;

    assert_eq!(listed["allowed"], json!(["merge", "rebase"]));
    assert_eq!(listed["default"], json!("merge"));
}

#[tokio::test]
async fn squash_is_the_default_when_the_repo_allows_it_and_nothing_was_used_before() {
    let setup = setup().await;
    let chat = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, ALL);

    assert_eq!(
        options(&setup.world, chat).await["default"],
        json!("squash")
    );
}

#[tokio::test]
async fn a_remembered_method_the_repo_no_longer_allows_falls_back_to_squash() {
    let setup = setup().await;
    let client = &setup.world.binary.client;
    let chat = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, ALL);
    let pin = merge_body(client, chat, json!({ "method": "rebase" })).await;
    git_post(client, chat, "merge", &pin).await;
    set_repo(&setup.world, NO_REBASE);

    assert_eq!(
        options(&setup.world, chat).await["default"],
        json!("squash")
    );
}

#[tokio::test]
async fn a_method_the_repo_stopped_allowing_is_refused_before_gh_merges() {
    let setup = setup().await;
    let client = &setup.world.binary.client;
    let chat = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, NO_SQUASH);

    let pin = merge_body(client, chat, json!({ "method": "squash" })).await;
    let refused = git_post(client, chat, "merge", &pin).await;

    assert_eq!(
        (refused.status, error_code(&refused)),
        (400, "invalid".to_owned()),
        "{}",
        refused.body
    );
    assert!(
        !setup.world.gh.calls().contains("pr merge"),
        "{}",
        setup.world.gh.calls()
    );
}
