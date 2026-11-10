#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::Value;
use support::pull_requests::PrWorld;

async fn teams(world: &PrWorld) -> support::client::HttpReply {
    let path = format!("/v1/projects/{}/pr-teams", world.project());

    world.world.binary.client.get(&path).await
}

#[tokio::test]
async fn the_owner_orgs_teams_are_listed() {
    let world = PrWorld::start().await;

    world.write("teams.json", r#"[{"slug":"core","name":"Core"}]"#);

    let reply = teams(&world).await;
    let list: Value = reply.json();

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(list["org"], "zain");
    assert_eq!(list["teams"][0]["slug"], "core");
    assert_eq!(world.calls_of("api orgs/zain/teams?per_page=100"), 1);
}

#[tokio::test]
async fn a_user_owner_or_a_403_lists_nothing() {
    let world = PrWorld::start().await;
    let none: Value = teams(&world).await.json();

    assert!(none["teams"].as_array().unwrap().is_empty());

    world.write("teams-error", "gh: Forbidden (HTTP 403)");

    let denied: Value = teams(&world).await.json();

    assert!(denied["teams"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn other_failures_are_errors() {
    let world = PrWorld::start().await;

    world.write("teams-error", "gh: Bad gateway (HTTP 502)");

    assert_ne!(teams(&world).await.status, 200);
}
