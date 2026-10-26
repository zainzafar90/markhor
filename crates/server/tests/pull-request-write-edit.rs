#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};

use support::pr_writes::write_body;
use support::pull_requests::{HEAD, PrWorld};

async fn send(world: &PrWorld, write: Value) -> support::client::HttpReply {
    world.send_write(&write_body(12, HEAD, write)).await
}

#[tokio::test]
async fn an_edit_patches_only_the_fields_it_was_given() {
    let world = PrWorld::start().await;

    world.seed(12);

    let reply = send(
        &world,
        json!({ "kind": "edit", "title": "New title", "body": null }),
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(
        world.writes(),
        vec!["gh api repos/zain/site/pulls/12 --method PATCH --input -"]
    );
    assert_eq!(
        serde_json::from_str::<Value>(&world.stdin(1)).unwrap(),
        json!({ "title": "New title" })
    );
}

#[tokio::test]
async fn an_edit_with_nothing_to_change_or_an_empty_title_is_refused() {
    let world = PrWorld::start().await;

    world.seed(12);

    for write in [
        json!({ "kind": "edit", "title": null, "body": null }),
        json!({ "kind": "edit", "title": "  ", "body": "x" }),
    ] {
        assert_eq!(send(&world, write).await.status, 400);
    }

    assert!(world.writes().is_empty());
}

#[tokio::test]
async fn ready_draft_close_and_reopen_use_their_own_fixed_verbs() {
    let world = PrWorld::start().await;

    world.seed(12);

    for write in [
        json!({ "kind": "ready", "ready": true }),
        json!({ "kind": "ready", "ready": false }),
        json!({ "kind": "open", "open": false }),
        json!({ "kind": "open", "open": true }),
    ] {
        let reply = send(&world, write).await;

        assert_eq!(reply.status, 200, "{}", reply.body);
    }

    assert_eq!(
        world.writes(),
        vec![
            "gh pr ready 12 --repo zain/site",
            "gh pr ready 12 --undo --repo zain/site",
            "gh pr close 12 --repo zain/site",
            "gh pr reopen 12 --repo zain/site"
        ]
    );
}
