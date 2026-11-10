#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "server-flow-kit/server-flow-kit-module.rs"]
mod kit;

use std::time::{Duration, Instant};

use kit::{Owner, assistant_texts, open, pair, until};
use markhor_adapter_fake::Barriers;
use markhor_contract::harness::Harness;
use markhor_mobile::{AgentKind, ChatHandle, NewChatChoices, SendMode};
use markhor_server::{
    AgentCliConfig, RECONCILE_TIMEOUT, ServerConfig, TerminalConfig, WorkspaceRoots,
    select_adapters, start_server,
};

const LIVE_WAIT: Duration = Duration::from_secs(180);

async fn reply_with(chat: &ChatHandle, word: &str, after: usize) {
    let deadline = Instant::now() + LIVE_WAIT;

    loop {
        let texts = assistant_texts(chat);
        let idle = !chat.composer_state(String::new(), 0).unwrap().running;

        if idle
            && texts
                .iter()
                .skip(after)
                .any(|each| each.to_uppercase().contains(word))
        {
            return;
        }

        assert!(Instant::now() < deadline, "no reply with {word}: {texts:?}");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/* runs real agents; spends tokens */
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn a_claude_chat_moved_to_codex_keeps_its_history() {
    let (dir, cache) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let home = dir.path().join("home");

    std::fs::create_dir_all(&home).unwrap();

    let barriers = Barriers::new();
    let adapters = select_adapters(
        &[Harness::Claude, Harness::Codex, Harness::Opencode],
        barriers.clone(),
    )
    .unwrap();
    let server = start_server(ServerConfig {
        bind: "127.0.0.1:0".parse().unwrap(),
        data_dir: dir.path().to_path_buf(),
        web_dir: None,
        dev_origins: Vec::new(),
        adapters,
        barriers,
        reconcile_timeout: RECONCILE_TIMEOUT,
        roots: WorkspaceRoots::resolve(&home, None).unwrap(),
        terminal: TerminalConfig::from_process(false),
        agent_cli: AgentCliConfig::from_process(),
    })
    .await
    .unwrap();
    let owner = Owner {
        http: reqwest::Client::new(),
        base: format!("http://{}", server.addr),
        token: server.token().to_owned(),
    };
    let (client, _vault) = pair(&owner, cache.path()).await;

    until("the agents", || {
        Some(()).filter(|()| client.agents().len() == 3)
    })
    .await;

    let id = client
        .create_chat_with(
            None,
            AgentKind::Claude,
            "Remember the word PAPAYA. Reply with just OK. Use no tools.".into(),
            Vec::new(),
            NewChatChoices::default(),
        )
        .await
        .unwrap();
    let chat = open(&client, &id).await;

    reply_with(&chat, "OK", 0).await;

    let before = assistant_texts(&chat).len();
    let done = chat
        .switch_agent(AgentKind::Codex, None, None)
        .await
        .unwrap();

    assert_eq!(done.settings.agent, AgentKind::Codex);

    chat.send(
        "Which word did I ask you to remember? Reply with just the word. Use no tools.".into(),
        vec![],
        SendMode::Queue,
        None,
    )
    .await
    .unwrap();
    reply_with(&chat, "PAPAYA", before).await;

    assert_eq!(chat.header().unwrap().agent, AgentKind::Codex);
    println!("live replies: {:?}", assistant_texts(&chat));

    for agent in [AgentKind::Claude, AgentKind::Codex, AgentKind::Opencode] {
        let view = client.new_chat_models(agent, None).await.unwrap();
        let labels: Vec<_> = view.models.iter().map(|m| m.label.clone()).collect();

        println!("{agent:?} models: {labels:?} problem: {:?}", view.problem);
    }
}
