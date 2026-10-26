#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use serde_json::json;

use support::git_actions::{git_post, merge_body};
use support::merge_methods::{ALL, chat_with_open_pr, options, set_repo, setup};
use support::workspace::{error_code, worktree_chat};

#[tokio::test]
async fn a_merge_with_a_method_becomes_the_default_for_the_repo() {
    let setup = setup().await;
    let client = &setup.world.binary.client;
    let chat = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, ALL);

    let pin = merge_body(client, chat, json!({ "method": "rebase" })).await;
    let merged = git_post(client, chat, "merge", &pin).await;

    assert_eq!(merged.status, 200, "{}", merged.body);
    assert!(
        setup.world.gh.calls().contains("pr merge 7 --rebase"),
        "{}",
        setup.world.gh.calls()
    );
    assert_eq!(
        options(&setup.world, chat).await["default"],
        json!("rebase")
    );
}

#[tokio::test]
async fn a_merge_without_a_method_uses_the_remembered_one() {
    let setup = setup().await;
    let client = &setup.world.binary.client;
    let first = chat_with_open_pr(&setup.world).await;

    set_repo(&setup.world, ALL);
    let pin = merge_body(client, first, json!({ "method": "rebase" })).await;
    git_post(client, first, "merge", &pin).await;

    let (second, created) = worktree_chat(client, setup.world.project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap()).to_path_buf();

    std::fs::write(folder.join("b.txt"), "b\n").unwrap();
    std::fs::remove_file(setup.world.gh.state.join("pr.json")).unwrap();

    for action in ["commit", "push", "pr"] {
        git_post(client, second, action, &json!({})).await;
    }

    let pin = merge_body(client, second, json!({})).await;
    let merged = git_post(client, second, "merge", &pin).await;

    assert_eq!(merged.status, 200, "{}", merged.body);
    let calls = setup.world.gh.calls();
    let rebases = calls.matches("pr merge 7 --rebase").count();

    assert_eq!(rebases, 2, "{calls}");
}

#[tokio::test]
async fn a_logged_out_gh_names_the_host_that_runs_the_chat() {
    let setup = setup().await;
    let client = &setup.world.binary.client;
    let chat = chat_with_open_pr(&setup.world).await;

    let pin = merge_body(client, chat, json!({})).await;

    std::fs::write(setup.world.gh.state.join("logged-out"), "").unwrap();

    let merge = git_post(client, chat, "merge", &pin).await;
    let url = format!("/v1/conversations/{chat}/git/merge-options");
    let listed = client.get(&url).await;

    for reply in [merge, listed] {
        let message = reply.value()["message"].as_str().unwrap().to_owned();

        assert_eq!(error_code(&reply), "gh_logged_out", "{}", reply.body);
        assert!(
            message.starts_with("gh is not signed in on ") && !message.contains("this server"),
            "{message}"
        );
    }
}
