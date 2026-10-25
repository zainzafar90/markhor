use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use zenro_contract::block::BlockKind;
use zenro_contract::command::CommandStatus;
use zenro_contract::event::RunEndStatus;
use zenro_contract::ids::{CommandId, ConversationId, RunId};

use crate::support::binary::{Binary, spawn_zenro_with};
use crate::support::flow::{WAIT, command_status, page, send_new, wait_status};
use crate::support::recovery::{
    RECOVERED_PAUSE, database, paused_reason, recorded_group, starts_in_journal, wait_reconciled,
};

pub struct AgentRun<'a> {
    pub data: &'a Path,
    pub harness: &'a str,
    pub env: (&'a str, PathBuf),
    pub extra_env: Option<(&'a str, PathBuf)>,
    pub cwd: PathBuf,
    pub prompt: &'a str,
    /* false: crash before the agent confirms */
    pub confirmed: bool,
}

pub struct AgentCrash {
    pub server: Binary,
    pub conversation: ConversationId,
    pub command: CommandId,
    pub group: u32,
}

pub fn adapter_fixture(crate_dir: &str, file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(crate_dir)
        .join("tests/fixtures")
        .join(file)
}

pub fn group_alive(group: u32) -> bool {
    /* SAFETY: signal 0 only checks existence */
    unsafe { libc::killpg(group as libc::pid_t, 0) == 0 }
}

/* orphans need a moment to be reaped */
pub async fn wait_group_gone(group: u32) {
    let deadline = Instant::now() + WAIT;

    while group_alive(group) {
        assert!(Instant::now() < deadline, "group {group} is still alive");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

pub fn unix_millis() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();

    u64::try_from(since.as_millis()).unwrap()
}

pub fn dispatched_at(data: &Path) -> String {
    database(data)
        .query_row("SELECT dispatched_at FROM run_dispatches", [], |row| {
            row.get(0)
        })
        .unwrap()
}

pub fn dispatched_run_id(data: &Path) -> RunId {
    let run_id: String = database(data)
        .query_row("SELECT run_id FROM run_dispatches", [], |row| row.get(0))
        .unwrap();

    RunId(uuid::Uuid::parse_str(&run_id).unwrap())
}

async fn start(run: &AgentRun<'_>) -> Binary {
    let mut envs = vec![(run.env.0, run.env.1.as_path())];

    if let Some((name, value)) = &run.extra_env {
        envs.push((name, value.as_path()));
    }

    spawn_zenro_with(run.data, &["--harness", run.harness], &envs).await
}

async fn wait_group(run: &AgentRun<'_>, crash: &AgentCrash) -> u32 {
    let client = &crash.server.client;

    if run.confirmed {
        wait_status(
            client,
            crash.conversation,
            crash.command,
            CommandStatus::Running,
        )
        .await;
    }

    let deadline = Instant::now() + WAIT;

    loop {
        if let Some(group) = recorded_group(run.data) {
            let status = command_status(client, crash.conversation, crash.command).await;

            assert!(run.confirmed || status == CommandStatus::Dispatching);

            return group;
        }

        assert!(Instant::now() < deadline, "no agent group recorded");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/* kill -9 mid-turn, rescript the fake, restart */
pub async fn crash_agent(run: &AgentRun<'_>, rescript: impl FnOnce()) -> AgentCrash {
    let first = start(run).await;
    let client = first.client.clone();
    let conversation = ConversationId::new_v7();
    let body = json!({ "conversation_id": conversation, "cwd": run.cwd.to_str().unwrap() });

    assert_eq!(client.post("/v1/conversations", &body).await.status, 201);

    let command = send_new(&client, conversation, run.prompt).await;
    let mut crash = AgentCrash {
        server: first,
        conversation,
        command,
        group: 0,
    };

    crash.group = wait_group(run, &crash).await;
    crash.server.child.kill().await.unwrap();
    assert!(group_alive(crash.group), "kill -9 leaves the agent group");

    rescript();

    /* its teardown would reap the group itself */
    let crashed = std::mem::replace(&mut crash.server, start(run).await);

    wait_group_gone(crash.group).await;
    drop(crashed);
    assert_eq!(
        recorded_group(run.data),
        None,
        "record cleared with the run"
    );

    crash
}

pub async fn assert_settled(
    crash: &AgentCrash,
    status: CommandStatus,
    outcome: &str,
    started: usize,
) -> String {
    let client = &crash.server.client;

    wait_status(client, crash.conversation, crash.command, status).await;

    let reconciled = wait_reconciled(client).await;

    assert_eq!(reconciled["outcome"], outcome, "{reconciled}");
    assert_eq!(starts_in_journal(client).await, started, "nothing re-sent");
    assert_eq!(
        paused_reason(client, crash.conversation).await.as_deref(),
        Some(RECOVERED_PAUSE)
    );

    reconciled["evidence"].as_str().unwrap().to_owned()
}

pub async fn run_end(crash: &AgentCrash) -> Option<(RunEndStatus, Option<String>)> {
    let blocks = page(&crash.server.client, crash.conversation).await.blocks;

    blocks.into_iter().find_map(|block| match block.kind {
        BlockKind::RunStatus { status, error, .. } => Some((status, error)),
        _ => None,
    })
}

pub async fn recovered_text(crash: &AgentCrash) -> Option<String> {
    let blocks = page(&crash.server.client, crash.conversation).await.blocks;

    blocks.into_iter().find_map(|block| match block.kind {
        BlockKind::AssistantText { text } if block.block_id.0.ends_with(":recovered") => Some(text),
        _ => None,
    })
}

pub fn read_lines(path: &Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}
