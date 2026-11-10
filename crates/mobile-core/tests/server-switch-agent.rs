#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "server-flow-kit/server-flow-kit-module.rs"]
mod kit;

use std::sync::Arc;

use kit::{assistant_texts, open, pair, start_agents, until};
use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::harness::Harness;
use markhor_mobile::{AgentKind, ChatHandle, MarkhorClient, NewChatChoices, SendMode};

struct Rig {
    claude: Arc<FakeAdapter>,
    codex: Arc<FakeAdapter>,
    client: Arc<MarkhorClient>,
    chat: Arc<ChatHandle>,
    _server: markhor_server::RunningServer,
    _dirs: (tempfile::TempDir, tempfile::TempDir),
}

async fn replied(chat: &ChatHandle, text: &str) {
    until("the reply", || {
        assistant_texts(chat)
            .iter()
            .any(|each| each.contains(text))
            .then_some(())
    })
    .await;
}

async fn rig() -> Rig {
    let (dir, cache) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let barriers = Barriers::new();
    let claude = FakeAdapter::new(barriers.clone());
    let codex = FakeAdapter::new(barriers);

    claude.push_script(Script::new().session().text("claude reply").completed());

    let agents = vec![
        (Harness::Claude, claude.clone()),
        (Harness::Codex, codex.clone()),
    ];
    let (server, owner) = start_agents(dir.path(), agents).await;
    let (client, _vault) = pair(&owner, cache.path()).await;

    until("the agents", || {
        Some(()).filter(|()| client.agents().len() == 2)
    })
    .await;

    let id = client
        .create_chat_with(
            None,
            AgentKind::Claude,
            "start".into(),
            Vec::new(),
            NewChatChoices::default(),
        )
        .await
        .unwrap();
    let chat = open(&client, &id).await;

    replied(&chat, "claude reply").await;
    until("the idle chat", || {
        Some(()).filter(|()| !chat.composer_state(String::new(), 0).unwrap().running)
    })
    .await;

    Rig {
        claude,
        codex,
        client,
        chat,
        _server: server,
        _dirs: (dir, cache),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_switched_chat_runs_its_next_message_on_the_new_agent() {
    let rig = rig().await;

    rig.codex
        .push_script(Script::new().session().text("codex reply").completed());

    let done = rig
        .chat
        .switch_agent(AgentKind::Codex, None, None)
        .await
        .unwrap();

    assert_eq!(done.settings.agent, AgentKind::Codex);
    assert_eq!(rig.chat.settings().agent, AgentKind::Codex);
    assert_eq!(rig.chat.header().unwrap().agent, AgentKind::Codex);

    rig.chat
        .send("carry on".into(), vec![], SendMode::Queue, None)
        .await
        .unwrap();
    replied(&rig.chat, "codex reply").await;

    assert_eq!(rig.claude.starts().len(), 1);
    assert_eq!(rig.codex.starts().len(), 1);
    assert_eq!(rig.client.agents().len(), 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn picking_the_old_agent_undoes_the_switch() {
    let rig = rig().await;

    rig.chat
        .switch_agent(AgentKind::Codex, None, None)
        .await
        .unwrap();

    let pending = rig.chat.pending_switch().await.unwrap().unwrap();

    assert_eq!(pending.agent, AgentKind::Claude);

    rig.chat
        .switch_agent(pending.agent, pending.acp_agent, Some(pending.model))
        .await
        .unwrap();

    assert_eq!(rig.chat.settings().agent, AgentKind::Claude);
    assert_eq!(rig.chat.pending_switch().await.unwrap(), None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn settings_save_after_a_switch() {
    let rig = rig().await;

    rig.chat
        .switch_agent(AgentKind::Codex, None, None)
        .await
        .unwrap();

    let change = markhor_mobile::SettingsChange {
        model: Some("gpt-test".into()),
        ..Default::default()
    };

    rig.chat.apply_settings(change).await.unwrap();

    assert_eq!(rig.chat.settings().model, "gpt-test");
}
