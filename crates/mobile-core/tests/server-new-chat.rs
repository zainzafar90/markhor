#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "server-flow-kit/server-flow-kit-module.rs"]
mod kit;

use kit::{assistant_texts, open, pair, rows_of, start_with, until};
use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_mobile::{AgentKind, NewChatChoices, RowBody};
use serde_json::json;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_chat_is_made_with_a_project_and_its_first_message_runs_once() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .text("hello from the fake")
            .completed(),
    );
    adapter.push_script(Script::new().session().text("never used").completed());

    let (_server, owner) = start_with(dir.path(), adapter.clone()).await;
    let project = kit::uuid_text();
    let folder = dir.path().join("home").join("proj-a");

    std::fs::create_dir_all(&folder).unwrap();
    owner
        .post(
            "/v1/projects/open",
            json!({ "project_id": project, "path": folder.to_str().unwrap(),
                    "name": "proj-a", "default_harness": "fake" }),
        )
        .await;

    let cache = tempfile::tempdir().unwrap();
    let (client, _vault) = pair(&owner, cache.path()).await;
    let agents = until("the agents", || {
        Some(client.agents()).filter(|each| !each.is_empty())
    })
    .await;

    assert_eq!(agents.len(), 1);
    assert_eq!(agents[0].agent, AgentKind::Fake);
    assert!(agents[0].is_default);

    let projects = client.projects().await.unwrap();

    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0].name, "proj-a");
    assert_eq!(projects[0].default_agent, AgentKind::Fake);

    let id = client
        .create_chat_with(
            Some(projects[0].id.clone()),
            AgentKind::Fake,
            "start the work".into(),
            Vec::new(),
            NewChatChoices::default(),
        )
        .await
        .unwrap();
    let chat = open(&client, &id).await;

    until("the reply", || {
        assistant_texts(&chat)
            .iter()
            .any(|text| text.contains("hello from the fake"))
            .then_some(())
    })
    .await;
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    let sent = rows_of(&chat)
        .iter()
        .filter(|row| matches!(&row.body, RowBody::User { text, .. } if text == "start the work"))
        .count();

    assert_eq!(sent, 1, "the first message shows once");
    assert_eq!(adapter.starts().len(), 1, "the agent ran it once");
    assert_eq!(
        chat.header().unwrap().project_name.as_deref(),
        Some("proj-a")
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_chat_without_a_project_still_runs() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().text("scratch reply").completed());

    let (_server, owner) = start_with(dir.path(), adapter.clone()).await;
    let cache = tempfile::tempdir().unwrap();
    let (client, _vault) = pair(&owner, cache.path()).await;

    until("the server environment", || {
        Some(()).filter(|()| !client.agents().is_empty())
    })
    .await;

    let id = client
        .create_chat_with(
            None,
            AgentKind::Fake,
            "no project".into(),
            Vec::new(),
            NewChatChoices::default(),
        )
        .await
        .unwrap();
    let chat = open(&client, &id).await;

    until("the reply", || {
        assistant_texts(&chat)
            .iter()
            .any(|text| text.contains("scratch reply"))
            .then_some(())
    })
    .await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_chosen_model_stays_the_chats_default_on_the_server() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().text("model reply").completed());

    let (_server, owner) = start_with(dir.path(), adapter.clone()).await;
    let cache = tempfile::tempdir().unwrap();
    let (client, _vault) = pair(&owner, cache.path()).await;

    until("the server environment", || {
        Some(()).filter(|()| !client.agents().is_empty())
    })
    .await;

    let choices = NewChatChoices {
        model: Some("fake-deep".into()),
        ..NewChatChoices::default()
    };
    let id = client
        .create_chat_with(None, AgentKind::Fake, "hi".into(), Vec::new(), choices)
        .await
        .unwrap();
    /* the model save runs after create returns */
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);

    loop {
        let list = owner.get("/v1/conversations").await;
        let model = list["conversations"]
            .as_array()
            .unwrap()
            .iter()
            .find(|each| each["conversation_id"] == id.as_str())
            .map(|chat| chat["default_model"].clone())
            .unwrap();

        if model == "fake-deep" || std::time::Instant::now() > deadline {
            assert_eq!(model, "fake-deep");

            break;
        }

        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
}
