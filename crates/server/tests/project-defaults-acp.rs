#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, ProjectId};
use markhor_contract::project::ProjectReply;
use markhor_contract::write::ConversationCreatedReply;
use serde_json::{Value, json};
use support::acp::AcpWorld;
use support::client::HttpReply;
use support::workspace::error_code;

async fn open(world: &AcpWorld) -> ProjectId {
    let id = ProjectId::new_v7();
    let body = json!({
        "project_id": id, "path": world.work.to_str().unwrap(), "default_harness": "fake",
    });
    let reply = world.client().post("/v1/projects/open", &body).await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    id
}

async fn update(world: &AcpWorld, project: ProjectId, body: Value) -> HttpReply {
    world
        .client()
        .post(&format!("/v1/projects/{project}/update"), &body)
        .await
}

async fn chat_in(world: &AcpWorld, project: ProjectId, extra: Value) -> HttpReply {
    let mut body = json!({ "conversation_id": ConversationId::new_v7(), "project_id": project });

    for (key, value) in extra.as_object().unwrap() {
        body[key] = value.clone();
    }

    world.client().post("/v1/conversations", &body).await
}

#[tokio::test]
async fn an_acp_default_starts_new_chats_with_that_agent() {
    let world = AcpWorld::start_with_home(json!({})).await;
    let project = open(&world).await;
    let set = update(
        &world,
        project,
        json!({ "default_harness": "acp", "default_acp_agent": "hermes" }),
    )
    .await;

    assert_eq!(set.status, 200, "{}", set.body);

    let stored = set.json::<ProjectReply>().project;

    assert_eq!(stored.default_harness, Harness::Acp);
    assert_eq!(
        stored.default_acp_agent.as_ref().map(|id| id.as_str()),
        Some("hermes")
    );

    let made = chat_in(&world, project, json!({})).await;

    assert_eq!(made.status, 201, "{}", made.body);

    let chat: ConversationCreatedReply = made.json();

    assert_eq!(chat.harness, Harness::Acp);
    assert_eq!(
        chat.acp_agent.as_ref().map(|id| id.as_str()),
        Some("hermes")
    );

    let again = world
        .client()
        .post(
            "/v1/conversations",
            &json!({ "conversation_id": chat.conversation_id, "project_id": project }),
        )
        .await;

    assert_eq!(again.status, 200, "{}", again.body);
    assert!(again.json::<ConversationCreatedReply>().replayed);

    let fake = chat_in(&world, project, json!({ "harness": "fake" })).await;

    assert_eq!(fake.status, 201, "{}", fake.body);
    assert_eq!(fake.json::<ConversationCreatedReply>().acp_agent, None);
}

#[tokio::test]
async fn an_acp_default_is_checked_like_a_new_chat() {
    let world = AcpWorld::start_with_home(json!({})).await;
    let project = open(&world).await;
    let bare = update(&world, project, json!({ "default_harness": "acp" })).await;
    let unknown = update(
        &world,
        project,
        json!({ "default_harness": "acp", "default_acp_agent": "gemini" }),
    )
    .await;

    assert_eq!(error_code(&bare), "invalid", "{}", bare.body);
    assert_eq!(error_code(&unknown), "invalid", "{}", unknown.body);

    let set = update(
        &world,
        project,
        json!({ "default_harness": "acp", "default_acp_agent": "hermes" }),
    )
    .await;
    let cleared = update(&world, project, json!({ "default_acp_agent": null })).await;

    assert_eq!(set.status, 200, "{}", set.body);
    assert_eq!(error_code(&cleared), "invalid", "{}", cleared.body);
}
