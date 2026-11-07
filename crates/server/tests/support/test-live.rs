use markhor_contract::block::{Block, BlockKind};
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId};
use markhor_contract::model_list::ModelsReply;

use markhor_adapter_fake::Barriers;
use markhor_server::{
    AgentCliConfig, RECONCILE_TIMEOUT, ServerConfig, TerminalConfig, WorkspaceRoots,
    select_adapters, start_server,
};

use crate::support::client::Client;
use crate::support::flow::{page, send};
use std::time::{Duration, Instant};

pub fn temp_repo(root: &std::path::Path) -> String {
    let repo = root.join("repo");

    std::fs::create_dir_all(&repo).unwrap();

    let made = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&repo)
        .status()
        .unwrap();

    assert!(made.success());

    std::fs::canonicalize(repo)
        .unwrap()
        .to_string_lossy()
        .into_owned()
}

/* the cheapest default the harness lists */
pub async fn cheap_model(client: &Client, harness: Harness) -> Option<String> {
    let path = format!("/v1/models?harness={}", harness.as_str());
    let reply: ModelsReply = client.get_patient(&path).await.json();
    let models = reply.agents.into_iter().next()?.models?;

    println!(
        "{harness:?} models: {:?}",
        models.iter().map(|m| &m.id).collect::<Vec<_>>()
    );

    ["haiku", "mini"].iter().find_map(|hint| {
        models
            .iter()
            .find(|m| m.id.to_lowercase().contains(hint))
            .map(|m| m.id.clone())
    })
}

pub fn reply_text(blocks: &[Block]) -> String {
    blocks
        .iter()
        .filter_map(|b| match &b.kind {
            BlockKind::AssistantText { text } => Some(text.clone()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn tool_calls(blocks: &[Block]) -> Vec<String> {
    blocks
        .iter()
        .filter_map(|b| match &b.kind {
            BlockKind::Tool {
                name,
                input_preview,
                ..
            } => Some(format!("{name}: {input_preview}")),
            _ => None,
        })
        .collect()
}

pub fn finished(blocks: &[Block], command: CommandId) -> bool {
    blocks.iter().any(|b| {
        b.command_id == Some(command)
            && matches!(&b.kind, BlockKind::UserText { status, .. } if status.is_terminal())
    })
}

/* sends one turn and waits for its terminal status */
pub async fn run_turn(client: &Client, id: ConversationId, text: &str) -> Vec<Block> {
    let command = CommandId::new_v7();
    let sent = send(client, id, command, text).await;

    assert_eq!(sent.status, 201, "{}", sent.body);

    let deadline = Instant::now() + Duration::from_secs(240);

    loop {
        let blocks = page(client, id).await.blocks;

        if finished(&blocks, command) {
            return blocks;
        }

        assert!(Instant::now() < deadline, "live run stuck: {blocks:?}");
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

/* the full input text of the named tool blocks */
pub fn tool_inputs(blocks: &[Block], tool: &str) -> Vec<String> {
    blocks
        .iter()
        .filter_map(|b| match &b.kind {
            BlockKind::Tool {
                name,
                input_preview,
                ..
            } if name == tool => Some(input_preview.clone()),
            _ => None,
        })
        .collect()
}

pub async fn start(dir: &std::path::Path, harness: Harness) -> (markhor_server::RunningServer, Client) {
    let home = dir.join("home");

    std::fs::create_dir_all(&home).unwrap();

    let barriers = Barriers::new();
    let server = start_server(ServerConfig {
        bind: "127.0.0.1:0".parse().unwrap(),
        data_dir: dir.to_path_buf(),
        web_dir: None,
        dev_origins: Vec::new(),
        adapters: select_adapters(&[harness], barriers.clone()).unwrap(),
        barriers,
        reconcile_timeout: RECONCILE_TIMEOUT,
        roots: WorkspaceRoots::resolve(&home, None).unwrap(),
        terminal: TerminalConfig::from_process(false),
        agent_cli: AgentCliConfig::from_process(),
    })
    .await
    .unwrap();
    let client = Client {
        addr: server.addr,
        token: Some(server.token().to_owned()),
        prefix: String::new(),
    };

    (server, client)
}
