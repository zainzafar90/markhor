#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_adapter_fake::Barriers;
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::event::ApprovalStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ApprovalId, CommandId, ConversationId};
use markhor_server::{
    AgentCliConfig, RECONCILE_TIMEOUT, ServerConfig, TerminalConfig, WorkspaceRoots,
    select_adapters, start_server,
};
use serde_json::json;

use support::approval::{approval_blocks, decide, resolutions};
use support::client::Client;
use support::flow::{journal, page, queue_next};
use support::live::{cheap_model, finished, reply_text, temp_repo, tool_calls};

const LIVE_WAIT: Duration = Duration::from_secs(240);
const PROMPT: &str = "Run the shell command `touch one.txt`, then run `touch two.txt` as a separate command. Reply DONE.";
/* codex remembers the exact command only */
const CODEX_PROMPT: &str =
    "Run the shell command `touch one.txt` twice, as two separate calls. Reply DONE.";

async fn start(dir: &std::path::Path, harness: Harness) -> (markhor_server::RunningServer, Client) {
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

async fn live_run(harness: Harness) {
    let dir = tempfile::tempdir().unwrap();
    let (server, client) = start(dir.path(), harness).await;
    let model = cheap_model(&client, harness).await;
    let id = ConversationId::new_v7();
    let cwd = temp_repo(dir.path());
    let body = json!({ "conversation_id": id, "harness": harness, "cwd": cwd });

    assert_eq!(client.post("/v1/conversations", &body).await.status, 201);

    let ask = json!({ "permission_mode": "ask" });
    let settings = client
        .post(&format!("/v1/conversations/{id}/settings"), &ask)
        .await;

    assert_eq!(settings.status, 200, "{}", settings.body);

    let command = CommandId::new_v7();
    let prompt = if harness == Harness::Codex {
        CODEX_PROMPT
    } else {
        PROMPT
    };
    let mut body = queue_next(command, prompt);

    body["settings"]["model"] = json!(model);
    println!("{harness:?} model: {model:?}");

    let sent = client
        .post(&format!("/v1/conversations/{id}/commands"), &body)
        .await;

    assert_eq!(sent.status, 201, "{}", sent.body);

    let deadline = Instant::now() + LIVE_WAIT;
    let mut answered: Vec<ApprovalId> = Vec::new();
    let blocks = loop {
        let blocks = page(&client, id).await.blocks;

        for (approval, status) in approval_blocks(&blocks) {
            if status == ApprovalStatus::Pending && !answered.contains(&approval) {
                let pick = if answered.is_empty() {
                    "allow_session"
                } else {
                    "allow"
                };

                println!("{harness:?} approval {approval} pending, answering {pick}");
                assert_eq!(decide(&client, approval, pick).await.status, 200);
                answered.push(approval);
            }
        }

        if finished(&blocks, command) {
            break blocks;
        }

        assert!(Instant::now() < deadline, "live run stuck: {blocks:?}");
        tokio::time::sleep(Duration::from_millis(500)).await;
    };
    let seen = approval_blocks(&blocks);
    let tools = tool_calls(&blocks);

    println!("{harness:?} approvals: {seen:?}");
    println!(
        "{harness:?} resolutions: {:?}",
        resolutions(&journal(&client).await)
    );
    println!("{harness:?} tools: {tools:?}");
    println!("{harness:?} reply: {}", reply_text(&blocks));

    assert!(tools.len() >= 2, "need two commands: {tools:?}");
    assert_eq!(seen.len(), 1, "the second command asked again: {seen:?}");
    assert_eq!(seen[0].1, ApprovalStatus::AllowedSession);
    assert!(reply_text(&blocks).to_uppercase().contains("DONE"));
    assert!(blocks.iter().any(|b| matches!(
        &b.kind,
        BlockKind::UserText {
            status: CommandStatus::Completed,
            ..
        }
    )));
    server.shutdown().await;
}

/* runs real agents; spends tokens */
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn claude_remembers_allow_for_session() {
    live_run(Harness::Claude).await;
}

/* runs real agents; spends tokens */
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore]
async fn codex_remembers_allow_for_session() {
    live_run(Harness::Codex).await;
}
