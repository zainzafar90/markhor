#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::block::ConversationList;
use markhor_contract::ids::{ConversationId, GroupId, ProjectId};
use markhor_contract::project::{ProjectList, ProjectReply};
use serde_json::{Value, json};
use support::accounts::{added, remove, start};
use support::client::Client;
use support::groups::{Target, body, post_group, states};
use support::workspace::{error_code, home, make_repo};

async fn claude_project(client: &Client, home: &std::path::Path) -> ProjectId {
    let id = ProjectId::new_v7();
    let path = make_repo(&home.join("site"));
    let body =
        json!({ "project_id": id, "path": path.to_str().unwrap(), "default_harness": "claude" });
    let reply = client.post("/v1/projects/open", &body).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    id
}

async fn update(client: &Client, project: ProjectId, body: Value) -> support::client::HttpReply {
    client
        .post(&format!("/v1/projects/{project}/update"), &body)
        .await
}

async fn chat_in(client: &Client, project: ProjectId, extra: Value) -> ConversationId {
    let id = ConversationId::new_v7();
    let mut body = json!({ "conversation_id": id, "project_id": project });

    for (key, value) in extra.as_object().unwrap() {
        body[key] = value.clone();
    }

    let reply = client.post("/v1/conversations", &body).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    id
}

async fn account_of(client: &Client, chat: ConversationId) -> Option<String> {
    let list: ConversationList = client.get("/v1/conversations").await.json();

    list.conversations
        .iter()
        .find(|row| row.conversation_id == chat)
        .unwrap()
        .account_id
        .map(|id| id.to_string())
}

#[tokio::test]
async fn a_default_account_starts_new_chats_until_it_is_cleared() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let project = claude_project(&client, &home(&world.server)).await;
    let account = added(&client, "claude", "Work").await;
    let id = account["account_id"].as_str().unwrap();
    let set = update(&client, project, json!({ "default_account_id": id })).await;

    assert_eq!(set.status, 200, "{}", set.body);
    assert_eq!(
        set.json::<ProjectReply>()
            .project
            .default_account_id
            .map(|each| each.to_string()),
        Some(id.to_owned())
    );

    let web = chat_in(&client, project, json!({})).await;

    assert_eq!(account_of(&client, web).await.as_deref(), Some(id));

    let targets = [Target::new("claude").ask(), Target::new("codex").ask()];
    let group = post_group(
        &client,
        &body(GroupId::new_v7(), Some(project), "in_folder", &targets),
    )
    .await;

    assert_eq!(states(&group), ["started", "started"], "{}", group.body);
    assert_eq!(
        account_of(&client, targets[0].chat).await.as_deref(),
        Some(id)
    );
    assert_eq!(account_of(&client, targets[1].chat).await, None);

    let cleared = update(&client, project, json!({ "default_account_id": null })).await;

    assert_eq!(cleared.status, 200, "{}", cleared.body);
    assert_eq!(
        cleared.json::<ProjectReply>().project.default_account_id,
        None
    );

    let later = chat_in(&client, project, json!({})).await;

    assert_eq!(account_of(&client, later).await, None);
    assert_eq!(account_of(&client, web).await.as_deref(), Some(id));
    world.server.stop();
}

#[tokio::test]
async fn a_default_account_is_checked_like_a_new_chat() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let project = claude_project(&client, &home(&world.server)).await;
    let other = added(&client, "codex", "Side").await;
    let unknown = update(
        &client,
        project,
        json!({ "default_account_id": ProjectId::new_v7() }),
    )
    .await;
    let wrong_agent = update(
        &client,
        project,
        json!({ "default_account_id": other["account_id"] }),
    )
    .await;

    assert_eq!(unknown.status, 404, "{}", unknown.body);
    assert_eq!(error_code(&wrong_agent), "invalid", "{}", wrong_agent.body);

    let list: ProjectList = client.get("/v1/projects").await.json();

    assert_eq!(list.projects[0].default_account_id, None);
    world.server.stop();
}

#[tokio::test]
async fn a_chat_on_another_agent_or_a_removed_account_starts_on_default() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let project = claude_project(&client, &home(&world.server)).await;
    let account = added(&client, "claude", "Work").await;
    let id = account["account_id"].as_str().unwrap();

    assert_eq!(
        update(&client, project, json!({ "default_account_id": id }))
            .await
            .status,
        200
    );

    let codex = chat_in(&client, project, json!({ "harness": "codex" })).await;

    assert_eq!(account_of(&client, codex).await, None);
    assert_eq!(remove(&client, id).await.status, 200);

    let after = chat_in(&client, project, json!({})).await;

    assert_eq!(account_of(&client, after).await, None);
    world.server.stop();
}
