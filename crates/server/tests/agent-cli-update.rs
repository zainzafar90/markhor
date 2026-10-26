#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::json;
use zenro_adapter_fake::HANG_DIRECTIVE;
use zenro_contract::agent_cli::{AgentUpdateReply, UpdateOutcome};
use zenro_contract::command::CommandStatus;
use zenro_contract::harness::Harness;
use zenro_contract::reply::{ErrorCode, ErrorReply};
use zenro_contract::warm::WarmChatsReply;

use support::agent_cli::{
    Fakes, current_update, fake, finished_update, list, new_chat, server, view,
};
use support::flow::{command_status, send_new, wait_status};

/* a codex whose --version follows a file the updater rewrites */
fn codex_body(version_file: &Path, update: &str) -> String {
    let version = version_file.display();

    format!(
        "case \"$1\" in\n--version) echo \"codex-cli $(cat '{version}')\";;\nlogin) echo 'Logged in using ChatGPT';;\nupdate) {update};;\nesac"
    )
}

fn slow_success(version_file: &Path) -> String {
    format!(
        "echo Downloading; sleep 1.5; echo 0.200.0 > '{}'; echo Installed",
        version_file.display()
    )
}

async fn start(client: &support::client::Client) -> support::client::HttpReply {
    client.post("/v1/agents/codex/update", &json!({})).await
}

struct World {
    _root: tempfile::TempDir,
    fakes: Fakes,
    server: support::server::TestServer,
}

fn world(update: impl Fn(&Path) -> String, update_limit: Duration) -> World {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());
    let version_file = root.path().join("codex.version");

    std::fs::write(&version_file, "0.150.0\n").unwrap();
    fakes.install("codex", &codex_body(&version_file, &update(&version_file)));

    let mut config = fakes.config(Vec::new());

    config.update_limit = update_limit;

    let server = server(root.path(), &[fake(Harness::Codex)], config);

    World {
        _root: root,
        fakes,
        server,
    }
}

#[tokio::test]
async fn an_update_is_refused_while_a_chat_of_that_agent_is_running() {
    let world = world(slow_success, Duration::from_secs(30));
    let client = world.server.client();
    let chat = new_chat(&client, "codex").await;
    let running = send_new(&client, chat, &format!("{HANG_DIRECTIVE} hold")).await;

    wait_status(&client, chat, running, CommandStatus::Running).await;

    let refused = start(&client).await;

    assert_eq!(refused.status, 409, "{}", refused.body);
    assert_eq!(refused.json::<ErrorReply>().error, ErrorCode::RunActive);
    assert!(
        refused.body.contains("Codex is running in 1 chat"),
        "{}",
        refused.body
    );
    assert_eq!(world.fakes.count("update"), 0, "the updater must not start");
}

#[tokio::test]
async fn an_update_with_no_running_chat_streams_its_output_then_reports_the_new_version() {
    let world = world(slow_success, Duration::from_secs(30));
    let client = world.server.client();
    let started: AgentUpdateReply = {
        let reply = start(&client).await;

        assert_eq!(reply.status, 202, "{}", reply.body);

        reply.json()
    };

    assert_eq!(started.update.outcome, UpdateOutcome::Running);
    assert_eq!(started.update.from_version.as_deref(), Some("0.150.0"));

    let began = Instant::now();
    let seen_early = loop {
        let now = current_update(&client, "codex").await;

        if now.output.contains("Downloading") {
            break now;
        }

        assert!(
            began.elapsed() < Duration::from_secs(5),
            "no output streamed"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    };

    assert_eq!(
        seen_early.outcome,
        UpdateOutcome::Running,
        "output came before the end"
    );
    assert!(began.elapsed() < Duration::from_millis(1_400));

    let done = finished_update(&client, "codex").await;

    assert_eq!(done.outcome, UpdateOutcome::Updated);
    assert_eq!(done.to_version.as_deref(), Some("0.200.0"));
    assert!(done.output.contains("Installed"));

    let agents = list(&client, false).await;

    assert_eq!(
        view(&agents, Harness::Codex).version.as_deref(),
        Some("0.200.0")
    );
}

#[tokio::test]
async fn a_second_press_while_one_update_runs_follows_it_instead_of_starting_another() {
    let world = world(slow_success, Duration::from_secs(30));
    let client = world.server.client();

    assert_eq!(start(&client).await.status, 202);

    let second = start(&client).await;

    assert_eq!(second.status, 200, "{}", second.body);
    assert!(second.json::<AgentUpdateReply>().replayed);

    finished_update(&client, "codex").await;

    assert_eq!(world.fakes.count("update"), 1);
}

#[tokio::test]
async fn a_message_sent_during_an_update_waits_in_the_queue_and_runs_after_it() {
    let world = world(slow_success, Duration::from_secs(30));
    let client = world.server.client();
    let chat = new_chat(&client, "codex").await;

    assert_eq!(start(&client).await.status, 202);

    let waiting = send_new(&client, chat, "hello after the update").await;

    tokio::time::sleep(Duration::from_millis(700)).await;

    assert_eq!(
        command_status(&client, chat, waiting).await,
        CommandStatus::Queued,
        "a run started while the agent was being replaced"
    );

    finished_update(&client, "codex").await;
    wait_status(&client, chat, waiting, CommandStatus::Completed).await;
}

#[tokio::test]
async fn a_failing_updater_is_failed_with_its_exit_code_and_last_line() {
    let world = world(
        |_| "echo Fetching; echo 'EACCES: permission denied' >&2; exit 1".to_owned(),
        Duration::from_secs(30),
    );
    let client = world.server.client();

    start(&client).await;

    let done = finished_update(&client, "codex").await;

    assert_eq!(done.outcome, UpdateOutcome::Failed);
    assert_eq!(done.exit_code, Some(1));
    assert_eq!(done.last_line.as_deref(), Some("EACCES: permission denied"));
}

#[tokio::test]
async fn an_updater_past_its_limit_is_unknown_not_failed_and_leaves_nothing_running() {
    let world = world(
        |_| "echo started; sleep 71".to_owned(),
        Duration::from_millis(600),
    );
    let client = world.server.client();

    start(&client).await;

    let done = finished_update(&client, "codex").await;

    assert_eq!(done.outcome, UpdateOutcome::Unknown);
    assert!(done.last_line.unwrap().contains("Refresh"));

    let ps = std::process::Command::new("ps")
        .args(["-axo", "command"])
        .output()
        .unwrap();
    let listing = String::from_utf8_lossy(&ps.stdout);

    let left: Vec<&str> = listing
        .lines()
        .filter(|line| line.trim() == "sleep 71")
        .collect();

    assert!(
        left.is_empty(),
        "the updater child outlived the limit: {left:?}"
    );
}

#[tokio::test]
async fn an_update_secret_in_the_output_is_redacted_before_the_page_sees_it() {
    let world = world(
        |_| "echo 'using token sk-live-0123456789abcdefghij now'".to_owned(),
        Duration::from_secs(30),
    );
    let client = world.server.client();

    start(&client).await;

    let done = finished_update(&client, "codex").await;

    assert!(!done.output.contains("sk-live"), "{}", done.output);
}

#[tokio::test]
async fn an_update_ends_the_parked_agents_of_that_agent_first() {
    let world = world(slow_success, Duration::from_secs(30));
    let client = world.server.client();
    let chat = new_chat(&client, "codex").await;
    let sent = send_new(&client, chat, "park me").await;

    wait_status(&client, chat, sent, CommandStatus::Completed).await;

    let parked: WarmChatsReply = client.get("/v1/settings/warm-chats").await.json();

    assert_eq!(
        parked.warm,
        vec![chat],
        "the chat must be parked before the update"
    );
    assert_eq!(start(&client).await.status, 202);

    let after: WarmChatsReply = client.get("/v1/settings/warm-chats").await.json();

    assert!(
        after.warm.is_empty(),
        "a parked agent still holds the old binary"
    );
}
