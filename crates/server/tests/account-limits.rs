#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::{Value, json};
use support::accounts::{added, chat_on, say, start};
use support::flow::{create_conversation, journal, of_type};
use support::usage_flow::{limits, limits_turn, window};

async fn reading(client: &support::client::Client) -> Value {
    client.get("/v1/usage/limits").await.value()
}

#[tokio::test]
async fn a_turn_on_an_account_keeps_its_limits_under_that_account_and_not_the_agents_default() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let work = added(&client, "claude", "Work").await;
    let id = work["account_id"].as_str().unwrap();
    let chat = chat_on(&client, "claude", id).await;

    world
        .claude
        .push_script(limits_turn(limits(vec![window("five_hour", 0.92)], None)));
    say(&client, chat, "count it").await;

    let reply = reading(&client).await;
    let claude = reply["agents"]
        .as_array()
        .unwrap()
        .iter()
        .find(|agent| agent["harness"] == "claude")
        .unwrap();
    let account = &reply["accounts"][0];

    assert_eq!(claude["latest"], Value::Null);
    assert_eq!(account["account_id"], json!(id));
    assert_eq!(account["label"], json!("Work"));
    assert_eq!(account["latest"]["account_id"], json!(id));
    assert_eq!(
        account["latest"]["windows"][0]["used_fraction"],
        json!(0.92)
    );

    let seen = journal(&client).await;
    let observed = of_type(&seen, "usage.limits_observed");

    assert_eq!(observed.len(), 1);
    world.server.stop();
}

#[tokio::test]
async fn two_accounts_of_one_agent_and_the_default_each_keep_their_own_reading() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let work = added(&client, "claude", "Work").await;
    let personal = added(&client, "claude", "Personal").await;
    let on_work = chat_on(&client, "claude", work["account_id"].as_str().unwrap()).await;
    let on_personal = chat_on(&client, "claude", personal["account_id"].as_str().unwrap()).await;
    let on_default = create_conversation(&client).await;

    for (chat, fraction) in [(on_work, 0.9), (on_personal, 0.2), (on_default, 0.5)] {
        world.claude.push_script(limits_turn(limits(
            vec![window("five_hour", fraction)],
            None,
        )));
        say(&client, chat, "go").await;
    }

    let reply = reading(&client).await;
    let used = |value: &Value| value["latest"]["windows"][0]["used_fraction"].clone();
    let by_label = |label: &str| {
        reply["accounts"]
            .as_array()
            .unwrap()
            .iter()
            .find(|account| account["label"] == label)
            .unwrap()
            .clone()
    };

    assert_eq!(used(&by_label("Work")), json!(0.9));
    assert_eq!(used(&by_label("Personal")), json!(0.2));
    assert_eq!(used(&reply["agents"][0]), json!(0.5));
    world.server.stop();
}

#[tokio::test]
async fn an_account_that_never_reported_is_listed_with_a_null_reading() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();

    added(&client, "codex", "Personal").await;

    let reply = reading(&client).await;

    assert_eq!(reply["accounts"][0]["label"], json!("Personal"));
    assert_eq!(reply["accounts"][0]["latest"], Value::Null);
    world.server.stop();
}

#[tokio::test]
async fn a_server_with_no_accounts_answers_limits_exactly_as_before() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let reply = reading(&world.server.client()).await;

    assert!(reply.get("accounts").is_none());
    world.server.stop();
}
